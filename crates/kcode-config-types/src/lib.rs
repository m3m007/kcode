use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

mod display;
mod update_policy;
pub use update_policy::{CrossProviderFailoverMode, UpdateChannel};
mod menubar;
mod power;
mod session;
pub use session::{HibernationMode, SessionConfig};
pub use {
    display::{DisplayConfig, ResumeOpenElsewhere, ResumeTimeMode},
    menubar::MenubarConfig,
    power::PowerConfig,
};
pub mod keybindings;
mod serde_lenient;
pub use keybindings::{
    KEYBINDING_DEFAULTS, KeybindingDefault, KeybindingIssue, KeybindingIssueKind,
    KeybindingPlatform, KeybindingProvenance, PlatformDefault, default_binding, default_binding_or,
    keybinding_default, keybinding_defaults_report, validate_keybinding_defaults,
};

/// Environment variable that overrides the scratch state root.
///
/// When set to a non-empty value it is used as the root for every default state
/// path ([`scratch_state_path`]) instead of the per-repository directory under
/// `~/.local/state/kcode/`. It does NOT change what `KCODE_HOME` means: `KCODE_HOME`
/// redirects the whole kcode home (including `config.toml`), while
/// `KCODE_STATE_DIR` redirects only generated state. If both are set,
/// `KCODE_STATE_DIR` wins for these paths.
pub const STATE_DIR_ENV: &str = "KCODE_STATE_DIR";

/// Platform state directory that hosts the kcode scratch tree.
///
/// Windows prefers `%LOCALAPPDATA%`; every other platform follows the brief's
/// `~/.local/state` layout. The final fallback is the OS temp dir, never the
/// working directory, so a missing home can never make a default state path
/// CWD-relative again.
fn platform_state_dir() -> PathBuf {
    #[cfg(windows)]
    if let Some(dir) = std::env::var_os("LOCALAPPDATA").filter(|value| !value.is_empty()) {
        return PathBuf::from(dir);
    }
    if let Some(home) = std::env::var_os("HOME").filter(|value| !value.is_empty()) {
        return PathBuf::from(home).join(".local").join("state");
    }
    if let Some(profile) = std::env::var_os("USERPROFILE").filter(|value| !value.is_empty()) {
        return PathBuf::from(profile).join(".local").join("state");
    }
    std::env::temp_dir().join("kcode-state")
}

/// Deterministic, filesystem-safe key for a working directory.
///
/// The same directory always produces the same 16-hex-character key, and two
/// different directories produce different keys (up to hash collision). The
/// canonical path is hashed when available so a symlinked route to the same
/// checkout shares one state directory; otherwise the raw path is hashed.
///
/// `DefaultHasher` is std-only and stable for a given Rust release, which keeps
/// this free of a new dependency (the brief forbids adding one).
pub fn repo_state_key(working_dir: &Path) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let canonical = std::fs::canonicalize(working_dir).unwrap_or_else(|_| working_dir.to_path_buf());
    let mut hasher = DefaultHasher::new();
    canonical.to_string_lossy().hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// Root directory for kcode's generated state (progress/plan documents, flush
/// bookkeeping, prune cache, search index).
///
/// Precedence, highest first:
/// 1. `KCODE_STATE_DIR`, when set and non-empty, used as the root (a relative
///    value is resolved against the current directory so the result is always
///    absolute).
/// 2. `~/.local/state/kcode/<repo-hash>/`, where `<repo-hash>` is
///    [`repo_state_key`] of the current working directory. Two different
///    checkouts therefore never share state, and one checkout keeps the same
///    directory across runs and sessions.
///
/// This is deliberately NOT derived from `KCODE_HOME`: `KCODE_HOME` remains a
/// config-home override that redirects the entire kcode home, and the scratch
/// root above still applies unless `KCODE_STATE_DIR` is explicitly set.
///
/// The directory is created best-effort so a missing scratch tree can never
/// fail a run; errors are ignored because every writer also creates its own
/// parents.
pub fn scratch_state_root() -> PathBuf {
    let root = match std::env::var_os(STATE_DIR_ENV).filter(|value| !value.is_empty()) {
        Some(dir) => {
            let path = PathBuf::from(dir);
            if path.is_absolute() {
                path
            } else {
                std::env::current_dir()
                    .unwrap_or_else(|_| PathBuf::from("."))
                    .join(path)
            }
        }
        None => {
            let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            platform_state_dir().join("kcode").join(repo_state_key(&cwd))
        }
    };
    let _ = std::fs::create_dir_all(&root);
    root
}

/// Absolute path for a generated state file named by `relative`, under
/// [`scratch_state_root`].
///
/// `relative` may contain subdirectories (`progress/flush-state.json`). The
/// result is always absolute, so a run started in directory A and resumed from
/// directory B writes to the same file.
pub fn scratch_state_path(relative: &str) -> String {
    scratch_state_root()
        .join(relative)
        .to_string_lossy()
        .into_owned()
}

/// Compaction mode
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum CompactionMode {
    /// Compact when context hits a fixed threshold (default)
    #[default]
    Reactive,
    /// Compact early based on predicted token growth rate
    Proactive,
    /// Compact based on semantic topic shifts and relevance scoring
    Semantic,
}

impl CompactionMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Reactive => "reactive",
            Self::Proactive => "proactive",
            Self::Semantic => "semantic",
        }
    }

    pub fn parse(input: &str) -> Option<Self> {
        match input.trim().to_ascii_lowercase().as_str() {
            "reactive" => Some(Self::Reactive),
            "proactive" => Some(Self::Proactive),
            "semantic" => Some(Self::Semantic),
            _ => None,
        }
    }
}

/// Session picker Enter action: "current-terminal" (default) or "new-terminal".
/// Ctrl+Enter performs the alternate action.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum SessionPickerResumeAction {
    NewTerminal,
    #[default]
    CurrentTerminal,
}

impl SessionPickerResumeAction {
    pub fn alternate(self) -> Self {
        match self {
            Self::NewTerminal => Self::CurrentTerminal,
            Self::CurrentTerminal => Self::NewTerminal,
        }
    }
}

/// How to display file diffs from edit/write tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiffDisplayMode {
    /// Don't show diffs at all.
    Off,
    /// Show diffs inline in the chat (default).
    #[default]
    Inline,
    /// Show the full inline diff in the chat without preview truncation.
    #[serde(
        rename = "full-inline",
        alias = "full_inline",
        alias = "fullinline",
        alias = "inline-full",
        alias = "inline_full",
        alias = "inlinefull",
        alias = "full"
    )]
    FullInline,
    /// Show full file with diff highlights in side panel, synced to scroll position.
    File,
}

impl DiffDisplayMode {
    pub fn is_inline(&self) -> bool {
        matches!(self, Self::Inline | Self::FullInline)
    }

    pub fn is_full_inline(&self) -> bool {
        matches!(self, Self::FullInline)
    }

    pub fn is_file(&self) -> bool {
        matches!(self, Self::File)
    }

    pub fn has_side_pane(&self) -> bool {
        matches!(self, Self::File)
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Off => Self::Inline,
            Self::Inline => Self::FullInline,
            Self::FullInline => Self::File,
            Self::File => Self::Off,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Off => "OFF",
            Self::Inline => "Inline",
            Self::FullInline => "Inline Full",
            Self::File => "File",
        }
    }
}

#[cfg(test)]
mod diff_display_mode_tests {
    use super::DiffDisplayMode;

    #[test]
    fn diff_mode_cycle_keeps_inline_and_file_modes() {
        use DiffDisplayMode::*;
        let mut mode = Off;
        for expected in [Inline, FullInline, File, Off, Inline] {
            mode = mode.cycle();
            assert_eq!(mode, expected);
        }
        for mode in [Off, Inline, FullInline, File] {
            assert_eq!(mode.has_side_pane(), mode == File);
            assert_eq!(mode.is_inline(), matches!(mode, Inline | FullInline));
            assert_eq!(mode.is_full_inline(), mode == FullInline);
            assert_eq!(mode.is_file(), mode == File);
        }
    }

    #[test]
    fn diff_mode_remaining_values_round_trip() {
        for mode in [
            DiffDisplayMode::Off,
            DiffDisplayMode::Inline,
            DiffDisplayMode::FullInline,
            DiffDisplayMode::File,
        ] {
            let encoded = serde_json::to_string(&mode).unwrap();
            assert_eq!(
                serde_json::from_str::<DiffDisplayMode>(&encoded).unwrap(),
                mode
            );
        }
    }
}

/// How to display mermaid diagrams.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiagramDisplayMode {
    /// Don't show diagrams in dedicated widgets (only inline in messages).
    ///
    /// `inline`/`off` are accepted spellings: diagrams still render inline in
    /// the transcript in this mode, and users reasonably write `"inline"`
    /// (issue #689).
    #[default]
    #[serde(alias = "inline", alias = "off")]
    None,
    /// Show diagrams in info widget margins (opportunistic, if space available).
    Margin,
    /// Show diagrams in a dedicated pinned pane (forces space allocation).
    Pinned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiagramPanePosition {
    #[default]
    Side,
    Top,
}

/// How much vertical spacing to use when rendering markdown blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MarkdownSpacingMode {
    /// Compact chat/TUI-oriented spacing.
    #[default]
    Compact,
    /// Document-style spacing between top-level blocks.
    Document,
}

/// How LaTeX math is rendered in terminal markdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LatexRenderingMode {
    /// Preserve the original LaTeX source and delimiters.
    None,
    /// Convert supported notation to terminal-friendly Unicode text.
    Unicode,
    /// Typeset formulas to PNG and display them with the terminal image protocol.
    #[default]
    Image,
}

impl LatexRenderingMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Unicode => "unicode",
            Self::Image => "image",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "none" | "raw" | "off" => Some(Self::None),
            "unicode" | "terminal" | "text" => Some(Self::Unicode),
            "image" | "images" | "png" => Some(Self::Image),
            _ => None,
        }
    }
}

impl MarkdownSpacingMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Document => "Document",
        }
    }
}

/// How to display the model's reasoning/thinking content in the TUI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReasoningDisplayMode {
    /// Never display reasoning content.
    #[default]
    Off,
    /// Keep every reasoning trace in the transcript (classic behavior).
    Full,
    /// Show only the *current* reasoning live; collapse it once the model
    /// commits an assistant message or tool call, then show the next one.
    Current,
}

impl ReasoningDisplayMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Full => "Full",
            Self::Current => "Current",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Off => Self::Current,
            Self::Current => Self::Full,
            Self::Full => Self::Off,
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "off" | "none" | "false" | "0" | "no" => Some(Self::Off),
            "full" | "all" | "true" | "1" | "yes" | "on" => Some(Self::Full),
            "current" | "live" | "ephemeral" | "collapse" => Some(Self::Current),
            _ => None,
        }
    }
}

/// Compaction configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CompactionConfig {
    /// Compaction mode: reactive (default), proactive, or semantic
    pub mode: CompactionMode,

    /// [reactive] Context fraction that starts background compaction.
    pub reactive_threshold: f32,

    /// [reactive] Alternative token threshold, whichever is reached first.
    /// Zero disables the token alternative.
    pub reactive_threshold_tokens: usize,

    /// [proactive] Number of turns to look ahead when projecting token growth
    pub lookahead_turns: usize,

    /// [proactive] EWMA alpha for token growth smoothing (0.0-1.0, higher = more recency bias)
    pub ewma_alpha: f32,

    /// [proactive/semantic] Minimum context fill level (0.0-1.0), alternatively
    /// satisfied by proactive_floor_tokens when that alternative is enabled.
    pub proactive_floor: f32,

    /// [proactive/semantic] Alternative minimum token count. Either this count
    /// or proactive_floor must be reached. Zero disables the token alternative.
    pub proactive_floor_tokens: usize,

    /// [proactive/semantic] Minimum number of token snapshots needed before proactive check
    pub min_samples: usize,

    /// [proactive/semantic] Number of stable turns (no growth) before suppressing proactive compact
    pub stall_window: usize,

    /// [proactive/semantic] Minimum turns between two compactions (cooldown)
    pub min_turns_between_compactions: usize,

    /// [semantic] Cosine similarity threshold below which a topic shift is detected (0.0-1.0)
    pub topic_shift_threshold: f32,

    /// [semantic] Cosine similarity above which a message is kept verbatim (0.0-1.0)
    pub relevance_keep_threshold: f32,

    /// [semantic] Number of recent turns to look at for building the "current goal" embedding
    pub goal_window_turns: usize,

    /// Hard cap on the token budget compaction measures against, regardless of
    /// the model's advertised context window. 0 = no cap (use the model window).
    ///
    /// Every turn re-sends the whole transcript, so on a 1M-window model the
    /// default 80%-of-window trigger lets a session reach ~800k tokens per
    /// request before anything folds. Set this to e.g. 200000 to compact earlier
    /// on large-window providers. This bounds the compaction trigger budget,
    /// not the final request size when recent messages cannot be compacted.
    pub max_context_tokens: usize,
}

impl Default for CompactionConfig {
    fn default() -> Self {
        Self {
            mode: CompactionMode::Reactive,
            reactive_threshold: 0.80,
            reactive_threshold_tokens: 400_000,
            lookahead_turns: 15,
            ewma_alpha: 0.3,
            proactive_floor: 0.40,
            proactive_floor_tokens: 150_000,
            min_samples: 3,
            stall_window: 5,
            min_turns_between_compactions: 10,
            topic_shift_threshold: 0.45,
            relevance_keep_threshold: 0.65,
            goal_window_turns: 5,
            max_context_tokens: 0,
        }
    }
}

/// Progress-flush configuration
///
/// Long-running turns on thinking models can spend tens of minutes inside two
/// or three tool rounds with no visible output, so a crash (SIGTERM, quota
/// error, restart) loses everything the model established: reasoning lives in
/// the context, and the context dies with the process. This feature injects a
/// periodic "write your progress to a file now" nudge into the turn loop,
/// between the tool results of one round and the next model call, so durable
/// state exists on disk long before the run ends.
///
/// The trigger is **time-primary** (the measured failure is time-shaped, not
/// turn- or token-shaped), with turn count and token growth as secondary and
/// tertiary triggers. A zero value disables the corresponding trigger.
///
/// Env overrides: `KCODE_FLUSH_INTERVAL_SECONDS`, `KCODE_FLUSH_EVERY_TURNS`,
/// `KCODE_FLUSH_TOKEN_THRESHOLD`, `KCODE_PROGRESS_FILE`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProgressConfig {
    /// Master switch. `false` disables flush tracking and injection entirely.
    pub enabled: bool,

    /// Primary trigger: seconds since the last flush before the nudge fires.
    /// Zero disables the time trigger.
    pub flush_interval_seconds: u64,

    /// Secondary trigger: turn-loop iterations since the last flush.
    /// Zero disables the turn trigger.
    pub flush_every_turns: u32,

    /// Tertiary trigger: tokens consumed since the last flush.
    /// Zero disables the token trigger.
    pub flush_token_threshold: u64,

    /// Path the nudge asks the model to write. Absolute by default, resolved
    /// under [`scratch_state_root`] so it never lands in the working tree; an
    /// explicit config/env value (including a relative one) is honoured as is.
    pub progress_file: String,

    /// Companion planning document named by the nudge. Absolute by default,
    /// same resolution as [`Self::progress_file`].
    pub plan_file: String,

    /// Machine-checked flush bookkeeping (`last_flush_ts`, `last_flush_turn`,
    /// `last_flush_tokens`). JSON rather than Markdown because the model is
    /// less likely to rewrite structured state it did not author. Absolute by
    /// default, same resolution as [`Self::progress_file`].
    pub state_file: String,

    /// When true the nudge lists the progress and plan paths so the model knows
    /// exactly which files to update.
    pub inject_doc_paths: bool,

    /// Hard cap on the rendered nudge, mirroring the hook-context cap. The
    /// nudge is short by design; this only bounds a misconfigured template.
    pub nudge_max_chars: usize,
}

impl Default for ProgressConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            flush_interval_seconds: 600,
            flush_every_turns: 5,
            flush_token_threshold: 40_000,
            progress_file: scratch_state_path("progress.md"),
            plan_file: scratch_state_path("plan.md"),
            state_file: scratch_state_path("progress/flush-state.json"),
            inject_doc_paths: true,
            nudge_max_chars: 8_000,
        }
    }
}

/// Context-prune compression configuration.
///
/// kcode protects prompt caching with an append-only context: a message that is
/// already in the cache must be byte-identical the next time it is sent, or the
/// cache misses and the whole prefix is re-billed. So any compression that runs
/// on the way into context has to be **deterministic** — identical input bytes
/// must produce identical output bytes on every run, with no clocks, no model
/// inference, and no hash-map iteration order leaking into the result. That is
/// what the forked `context-prune` library provides (JSON compact reserialize,
/// ANSI strip, CR-overwrite collapse, repeated-line dedupe, tree-sitter Rust
/// skeleton, content-hash cache), and this section decides where it runs.
///
/// Two stages, both opt-in:
/// - **file-read**: the `read` tool's output is compressed before it enters
///   context — Rust sources go through the tree-sitter skeleton (signatures
///   kept, bodies elided) when `skeleton` is on, other text through the general
///   text compressor.
/// - **tool-output**: every tool result (bash/read/etc.) goes through the
///   general text compressor before it enters context.
///
/// The raw payload is never destroyed: it is stored in the content-hash cache
/// keyed by SHA-256 of the input, so the model can retrieve the full output.
///
/// **Fail-open**: any compression error passes the original payload through
/// unchanged (and logs a warning). A broken or unwritable cache degrades to
/// plain recomputation, never to a lost read.
///
/// Defaults to `enabled = false` — zero behavior change until opted in.
///
/// Env overrides: `KCODE_PRUNE_ENABLED`, `KCODE_PRUNE_MIN_BYTES`,
/// `KCODE_PRUNE_REPEATED_THRESHOLD`, `KCODE_PRUNE_SKELETON`,
/// `KCODE_PRUNE_CACHE_PATH`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ContextPruneConfig {
    /// Master switch. `false` (the default) leaves every read and tool result
    /// byte-identical to today: no compression, no cache writes, no logging.
    pub enabled: bool,

    /// Minimum payload size in bytes eligible for compression. Payloads smaller
    /// than this pass through untouched, so short reads and small tool results
    /// are never rewritten. Mirrors upstream `CompressConfig::min_size`.
    pub min_bytes: usize,

    /// Consecutive identical lines needed before the dedupe collapse fires.
    /// Mirrors upstream `CompressConfig::dedupe_threshold`.
    pub repeated_threshold: usize,

    /// Skeletonize Rust sources at the file-read stage (keep signatures, drop
    /// bodies). When false, Rust files go through the general text compressor.
    pub skeleton: bool,

    /// Path of the SQLite content-hash cache holding raw payloads. Absolute by
    /// default, resolved under [`scratch_state_root`]; an explicit config/env
    /// value (including a relative one) is honoured as is. Empty disables the
    /// cache, which means the raw payload is not retained and compression still
    /// runs.
    pub cache_path: String,
}

impl Default for ContextPruneConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            // Upstream's own default: only compress payloads that are large
            // enough for the transforms to pay for themselves.
            min_bytes: 2048,
            repeated_threshold: 3,
            skeleton: true,
            cache_path: scratch_state_path("prune/cache.db"),
        }
    }
}

/// Harness-side parallel execution of independent read-only tool calls.
///
/// When one model response carries several tool calls, the harness executes the
/// leading run of independent, read-only calls concurrently and merges their
/// results back in the model's original tool-call order. This changes *when*
/// calls run, never *what* enters the conversation, so the provider prompt cache
/// and the transcript bytes are unaffected.
///
/// The independence proof is deliberately conservative: a static allow-list of
/// tool names that are read-only, exactly the rule Anthropic documents for
/// parallel tool use ("independent, read-only operations are usually safe to run
/// in parallel"), and the same rule Qwen Code and MyCodeAgent ship. Anything
/// that writes, or that is not on the allow-list, stays sequential, so ordering
/// hazards cannot be introduced by this feature.
///
/// Defaults are **disabled**: with `enabled = false` the harness takes the exact
/// sequential code path it always took.
///
/// Env overrides: `KCODE_PARALLEL_TOOLS_ENABLED`,
/// `KCODE_PARALLEL_TOOLS_MAX_CONCURRENCY`,
/// `KCODE_PARALLEL_TOOLS_READ_ONLY_TOOLS` (comma- or whitespace-separated).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ParallelToolsConfig {
    /// Master switch. `false` (the default) leaves tool execution exactly as it
    /// was: one call at a time, in the model's order.
    pub enabled: bool,

    /// Tool names whose calls are independent and read-only, and therefore safe
    /// to run concurrently. Only calls whose name appears here may be
    /// parallelized; an empty list means nothing is parallelized.
    ///
    /// No built-in list is compiled in: the operator states which of *their*
    /// tools are read-only, because only they know what an MCP tool named
    /// `deploy_preview` actually does.
    pub read_only_tools: Vec<String>,

    /// Maximum number of allow-listed calls in flight at once. `1` serializes
    /// them (still through the parallel code path), `0` is treated as `1`
    /// rather than as "unlimited", so a config that cannot be parsed into a
    /// positive number never becomes an unbounded fan-out, and values above
    /// the run's length are clamped to it.
    pub max_concurrency: usize,

    /// Whether a configured `pre_tool` hook may run *inside each parallel
    /// worker* (once per call) instead of forcing the whole round sequential.
    ///
    /// A `pre_tool` hook already runs per call inside `Registry::execute`,
    /// which the parallel path uses unchanged, so the hook is never bypassed by
    /// parallelism — only serialized by the conservative default. Setting this
    /// to `true` is the operator's assertion that their hook is a **pure
    /// per-call function of its input**: no cross-call state, counters,
    /// ordering, or rate limits whose effects would race under concurrency.
    ///
    /// Default `false` preserves the conservative behavior: any configured
    /// `pre_tool` hook keeps the round sequential (and logs a one-time warning
    /// so the disable is never silent). A hook that is order-sensitive or
    /// stateful must leave this `false`.
    pub run_hooks_in_parallel: bool,
}

impl Default for ParallelToolsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            read_only_tools: Vec::new(),
            max_concurrency: 1,
            run_hooks_in_parallel: false,
        }
    }
}

impl ParallelToolsConfig {
    /// True when `name` is on the read-only allow-list. Matching is exact,
    /// matching how every other kcode tool allow-list compares names.
    pub fn allows_parallel(&self, name: &str) -> bool {
        self.enabled
            && self.read_only_tools.iter().any(|entry| entry == name)
    }
}

/// Built-in metadata file-search index backing the `search_index` tool.
///
/// Answers "where is X" (a file or a symbol) from a maintained index in ONE
/// tool call instead of N model-driven greps. Filesystem search burns turns
/// and each turn is a full cache read, so the index exists to collapse that
/// fan-out into a single deterministic call.
///
/// **This is a built-in kcode tool, not a preloaded MCP server.** The research
/// that motivated it (`RESEARCH-index-and-parallel.md`) measured an MCP-delivered
/// index at 1.66x tokens plus an extra ToolSearch turn, while the built-in route
/// is what the tool-surface recommendation actually calls for.
///
/// **Determinism / cache-safety is the whole point.** kcode protects prompt
/// caching with an append-only context, so the same query must return
/// byte-identical bytes on every run: results are ordered by
/// `(path, line, kind, name)` with `COLLATE BINARY` and rendered by a single
/// pure formatter with no clocks, no hash-map iteration order, and no floats.
/// This is the contract `codegraph-rust` states (no model calls, no embeddings,
/// canonical output guarded by byte-stable fixtures) and it is copied here.
///
/// **Refresh is incremental and freshness is explicit.** Files are fingerprinted
/// by size, mtime and content hash (never by commit), only changed/new/removed
/// paths are rewritten, and the answer carries a freshness flag so the model
/// knows when the index could not be trusted. That mirrors reflex-search's
/// `meta.db` + `can_trust_results` design, which is the proven shape for this.
///
/// Defaults to `enabled = false` — with the switch off the tool answers with a
/// disabled notice and never creates or touches an index file.
///
/// Env overrides: `KCODE_SEARCH_ENABLED`, `KCODE_SEARCH_INDEX_PATH`,
/// `KCODE_SEARCH_REFRESH`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchIndexConfig {
    /// Master switch. `false` (the default) makes `search_index` a no-op: it
    /// returns the disabled notice without opening, creating, or writing any
    /// index file.
    pub enabled: bool,

    /// Path of the SQLite index. Absolute by default, resolved under
    /// [`scratch_state_root`]; an explicit config/env value (including a
    /// relative one) is honoured as is. Empty restores the default.
    pub index_path: String,

    /// When the index is refreshed:
    /// - `on_write`: every tool call refreshes first (default) — always fresh,
    ///   and cheap because the refresh is incremental.
    /// - `on_query`: refresh only when the freshness check says the index is
    ///   stale.
    /// - `manual`: never refresh automatically; the answer reports stale.
    pub refresh: String,

    /// Maximum number of results returned per call. Bounds the answer so a
    /// broad query cannot flood the context.
    pub max_results: usize,

    /// Largest file, in bytes, eligible for content indexing. Larger files are
    /// indexed by path only, which keeps the index small on generated or
    /// vendored trees.
    pub max_file_bytes: usize,
}

impl Default for SearchIndexConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            index_path: scratch_state_path("search/index.db"),
            refresh: "on_write".to_string(),
            max_results: 50,
            max_file_bytes: 1_048_576,
        }
    }
}

impl SearchIndexConfig {
    /// Refresh modes this build understands. An unrecognized value is ignored
    /// by the env override rather than trusted, so a typo degrades to the
    /// config default instead of silently disabling refresh.
    pub const REFRESH_MODES: [&'static str; 3] = ["on_write", "on_query", "manual"];

    /// True when `mode` is a refresh mode this build implements.
    pub fn is_known_refresh(mode: &str) -> bool {
        Self::REFRESH_MODES.iter().any(|known| *known == mode)
    }

    /// The effective refresh mode, falling back to the default for anything
    /// unrecognized so a malformed config cannot disable freshness.
    pub fn effective_refresh(&self) -> &'static str {
        match self.refresh.as_str() {
            "on_query" => "on_query",
            "manual" => "manual",
            _ => "on_write",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum NamedProviderType {
    #[serde(alias = "openai-compatible", alias = "openai_compatible")]
    #[default]
    OpenAiCompatible,
    #[serde(alias = "anthropic-compatible", alias = "anthropic_compatible")]
    AnthropicCompatible,
    OpenRouter,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum NamedProviderAuth {
    #[serde(alias = "Bearer", alias = "BEARER")]
    #[default]
    Bearer,
    #[serde(alias = "Header", alias = "HEADER")]
    Header,
    #[serde(alias = "None", alias = "NONE")]
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default)]
pub struct NamedProviderModelConfig {
    pub id: String,
    /// Explicitly enable or disable `/effort` for this model. When omitted,
    /// the provider-level setting and built-in model-family detection apply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<bool>,
    /// Reasoning effort selected when this model becomes active. This overrides
    /// `[provider].openai_reasoning_effort` for this model only.
    #[serde(
        default,
        alias = "reasoning-effort",
        skip_serializing_if = "Option::is_none"
    )]
    pub reasoning_effort: Option<String>,
    #[serde(
        default,
        alias = "context_limit",
        alias = "context-length",
        alias = "context-window",
        alias = "context_length",
        skip_serializing_if = "Option::is_none"
    )]
    pub context_window: Option<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub input: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct NamedProviderConfig {
    #[serde(rename = "type")]
    pub provider_type: NamedProviderType,
    pub base_url: String,
    pub api: Option<String>,
    pub auth: NamedProviderAuth,
    pub auth_header: Option<String>,
    /// Extra HTTP headers sent with every request to this provider.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub headers: std::collections::BTreeMap<String, String>,
    pub api_key_env: Option<String>,
    pub api_key: Option<String>,
    pub env_file: Option<String>,
    pub default_model: Option<String>,
    pub requires_api_key: Option<bool>,
    #[serde(default)]
    pub provider_routing: bool,
    #[serde(default)]
    pub model_catalog: bool,
    #[serde(default)]
    pub allow_provider_pinning: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub models: Vec<NamedProviderModelConfig>,
    /// Extra top-level JSON fields merged into every chat/completions request
    /// body sent to this provider. Lets users inject non-standard parameters
    /// some OpenAI-compatible backends require (e.g. NVIDIA NIM DeepSeek-V4
    /// needs `chat_template_kwargs = { thinking = true, reasoning_effort = "high" }`).
    /// Must be a JSON object; keys here override kcode-generated body fields.
    #[serde(default, alias = "extra-body", skip_serializing_if = "Option::is_none")]
    pub extra_body: Option<serde_json::Value>,
    /// Whether this endpoint accepts the DeepSeek-style top-level
    /// `reasoning_effort` request field (`/effort` support). When unset, kcode
    /// auto-detects it from the active model id (DeepSeek-family models
    /// support it regardless of which gateway serves them). Set `false` to
    /// suppress auto-detection for strict-schema endpoints.
    #[serde(
        default,
        alias = "supports-reasoning-effort",
        alias = "reasoning_effort",
        skip_serializing_if = "Option::is_none"
    )]
    pub supports_reasoning_effort: Option<bool>,
    /// Disable model-name based reasoning detection for this profile. Explicit
    /// provider/model capability settings continue to work.
    #[serde(default, alias = "disable-reasoning-heuristics")]
    pub disable_reasoning_heuristics: bool,
}

impl Default for NamedProviderConfig {
    fn default() -> Self {
        Self {
            provider_type: NamedProviderType::OpenAiCompatible,
            base_url: String::new(),
            api: None,
            auth: NamedProviderAuth::Bearer,
            auth_header: None,
            headers: std::collections::BTreeMap::new(),
            api_key_env: None,
            api_key: None,
            env_file: None,
            default_model: None,
            requires_api_key: None,
            provider_routing: false,
            model_catalog: false,
            allow_provider_pinning: false,
            models: Vec::new(),
            extra_body: None,
            supports_reasoning_effort: None,
            disable_reasoning_heuristics: false,
        }
    }
}

/// Remembered trust decisions for external auth sources managed by other tools.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AuthConfig {
    /// External auth source ids that the user has approved kcode to read/use.
    pub trusted_external_sources: Vec<String>,
    /// Path-bound approvals for external auth sources managed by other tools.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trusted_external_source_paths: Vec<String>,
}

/// Agent-specific model defaults.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentsConfig {
    /// Optional default model override for spawned swarm/subagent sessions.
    ///
    /// Leave unset (or use `"inherit"` / `"coordinator"`) to have spawned swarm
    /// agents inherit the spawning coordinator's model. Set to a concrete model
    /// string to change the worker default.
    pub swarm_model: Option<String>,
    /// Opt in to agent-selected worker models, restricted to the exact allowlist.
    pub swarm_model_selection: bool,
    /// Exact model/route strings the agent may request. Empty denies all overrides.
    pub swarm_model_allowlist: Vec<String>,
    /// Reasoning effort for spawned swarm workers (`"low"`, `"medium"`,
    /// `"high"`, ...). The swarm tool does not let agents choose worker
    /// effort. Unset means `"low"`.
    pub swarm_effort: Option<String>,
    /// Root reasoning effort in swarm mode. Unset or invalid means `low`.
    /// This does not change worker effort (`swarm_effort`).
    pub swarm_root_effort: Option<String>,
    /// Default terminal mode for swarm-created agents.
    pub swarm_spawn_mode: SwarmSpawnMode,
    /// Maximum percentage (1-90) of the chat column height the inline swarm
    /// gallery band may occupy. Leave unset to use the built-in default (40%).
    /// Lower values keep more of the transcript visible; set near the minimum
    /// to effectively collapse the gallery to a thin strip.
    pub swarm_gallery_max_pct: Option<u8>,
    /// Layout of the inline swarm strip above the status line:
    /// `"vertical"` (default) lists one agent per row (session icon + status
    /// glyph + task), capped to a few lines; `"horizontal"` packs all agents
    /// as chips on a single row.
    #[serde(default)]
    pub swarm_strip_layout: SwarmStripLayout,
    /// Jev Decisions provider for recall: auto, openrouter, typesafe, laya,
    /// aimlapi, or kcode. Auto uses a provider-specific BYOK credential before Jcode.
    #[serde(default = "default_memory_jev_provider")]
    pub memory_jev_provider: String,
    /// Optional model override for memory Jev Decisions.
    pub memory_jev_model: Option<String>,
    /// Optional model override for browser Jev Decisions.
    pub browser_jev_model: Option<String>,
    /// Optional model override for voice Jev Decisions.
    pub voice_jev_model: Option<String>,
    /// Minimum Jev relevance probability. Invalid values fail closed.
    #[serde(default = "default_memory_jev_threshold")]
    pub memory_jev_threshold: f32,
    /// Optional model override for memory extraction only, never recall.
    pub memory_model: Option<String>,
    /// Whether optional automatic memory extraction may use a text-generating
    /// sidecar. Recall always uses Jev and is independent of this setting.
    #[serde(default = "default_memory_sidecar_enabled")]
    pub memory_sidecar_enabled: bool,
    /// Legacy setting, retained for config compatibility. Jev recall ignores it.
    #[serde(default = "default_memory_rerank_cadence")]
    pub memory_rerank_cadence: usize,
    /// Legacy setting, retained for config compatibility. Jev recall ignores it.
    #[serde(default = "default_memory_rerank_votes")]
    pub memory_rerank_votes: usize,
    /// Legacy setting, retained for config compatibility. Jev recall ignores it.
    #[serde(default = "default_memory_rerank_min_agree")]
    pub memory_rerank_min_agree: usize,
    /// Legacy benchmark/debug embedding backend. Jev recall never uses it.
    #[serde(default = "default_memory_embedding_backend")]
    pub memory_embedding_backend: String,
    /// OpenAI embedding model name when `memory_embedding_backend = "openai"`.
    /// Unset = `text-embedding-3-small`. Env: `KCODE_MEMORY_EMBEDDING_MODEL`.
    #[serde(default)]
    pub memory_embedding_model: Option<String>,
    /// Optional override for the embeddings API base URL (no trailing slash),
    /// for OpenAI-compatible gateways. Unset = `https://api.openai.com/v1`.
    /// Env: `KCODE_MEMORY_EMBEDDING_BASE_URL`.
    #[serde(default)]
    pub memory_embedding_base_url: Option<String>,
    /// Optional override for the remote embedding dimensionality (vector-space
    /// metadata / sanity checks). Unset = inferred from the model name.
    #[serde(default)]
    pub memory_embedding_dim: Option<usize>,
    /// Maximum number of live swarm worker agents in one swarm. This is the RAM
    /// safety budget for spawning. Completed/stopped workers do not consume
    /// slots. `0` disables this configurable guard,
    /// leaving only the absolute `MAX_SWARM_MEMBERS` hard cap.
    /// Env override: `KCODE_SWARM_MAX_CONCURRENT_AGENTS`.
    #[serde(default = "default_swarm_max_concurrent_agents")]
    pub swarm_max_concurrent_agents: usize,
    /// Stalled-worker watchdog window in seconds. A running swarm worker with
    /// no streamed tokens, tool events, or task heartbeats for this long, and
    /// no tool currently executing, is flagged as stalled in swarm status and
    /// its coordinator is notified once. `0` disables the watchdog.
    /// Env override: `KCODE_SWARM_STALL_AFTER_SECS`.
    #[serde(default = "default_swarm_stall_after_secs")]
    pub swarm_stall_after_secs: u64,
    /// When the watchdog flags a worker as stalled, also queue a short nudge
    /// message into the worker's own session. Off by default.
    /// Env override: `KCODE_SWARM_STALL_NUDGE`.
    #[serde(default)]
    pub swarm_stall_nudge: bool,
    /// Consecutive tool rounds in which *every* call failed schema validation
    /// (e.g. a model emitting `null` or non-object arguments) before the turn
    /// is ended with the actionable `Invalid tool calls:` error.
    ///
    /// Lower values fail fast on a model stuck in a malformed-call loop; higher
    /// values survive transient model mistakes without killing a long run.
    /// Rounds below the cap are corrected in-band: the validation error plus the
    /// failing tool's expected input schema are injected as a system reminder,
    /// nothing is executed, and the provider session is reset once per streak.
    ///
    /// `0` is treated as the built-in default (a cap of 0 would end the turn on
    /// the first malformed round, before any correction could be injected).
    /// Env override: `KCODE_MALFORMED_TOOL_CALL_ROUNDS`.
    #[serde(default = "default_malformed_tool_call_rounds")]
    pub malformed_tool_call_rounds: u32,
}

fn default_swarm_stall_after_secs() -> u64 {
    600
}

fn default_malformed_tool_call_rounds() -> u32 {
    5
}

fn default_swarm_max_concurrent_agents() -> usize {
    32
}

fn default_memory_embedding_backend() -> String {
    "local".to_string()
}

fn default_memory_jev_provider() -> String {
    "auto".to_string()
}

fn default_memory_jev_threshold() -> f32 {
    0.8
}

fn default_memory_sidecar_enabled() -> bool {
    true
}

fn default_memory_rerank_cadence() -> usize {
    3
}

fn default_memory_rerank_votes() -> usize {
    2
}

fn default_memory_rerank_min_agree() -> usize {
    2
}

impl Default for AgentsConfig {
    fn default() -> Self {
        Self {
            swarm_model: None,
            swarm_model_selection: false,
            swarm_model_allowlist: Vec::new(),
            swarm_effort: None,
            swarm_root_effort: None,
            swarm_spawn_mode: SwarmSpawnMode::default(),
            swarm_gallery_max_pct: None,
            swarm_strip_layout: SwarmStripLayout::default(),
            memory_jev_provider: default_memory_jev_provider(),
            memory_jev_model: None,
            browser_jev_model: None,
            voice_jev_model: None,
            memory_jev_threshold: default_memory_jev_threshold(),
            memory_model: None,
            memory_sidecar_enabled: default_memory_sidecar_enabled(),
            memory_rerank_cadence: default_memory_rerank_cadence(),
            memory_rerank_votes: default_memory_rerank_votes(),
            memory_rerank_min_agree: default_memory_rerank_min_agree(),
            memory_embedding_backend: default_memory_embedding_backend(),
            memory_embedding_model: None,
            memory_embedding_base_url: None,
            memory_embedding_dim: None,
            swarm_max_concurrent_agents: default_swarm_max_concurrent_agents(),
            swarm_stall_after_secs: default_swarm_stall_after_secs(),
            swarm_stall_nudge: false,
            malformed_tool_call_rounds: default_malformed_tool_call_rounds(),
        }
    }
}

impl AgentsConfig {
    /// Validate an agent-supplied override before resolving any provider route.
    /// Matching is exact: a bare model never authorizes another provider's route.
    pub fn validate_swarm_model_request(&self, model: Option<&str>) -> Result<(), &'static str> {
        let Some(model) = model else {
            return Ok(());
        };
        if !self.swarm_model_selection {
            return Err(
                "Agent-selected swarm models are disabled. Omit model to use the user-configured default.",
            );
        }
        if model.trim().is_empty()
            || !self
                .swarm_model_allowlist
                .iter()
                .any(|allowed| allowed == model)
        {
            return Err(
                "Requested swarm model is not in agents.swarm_model_allowlist. Omit model to use the user-configured default.",
            );
        }
        Ok(())
    }

    /// Resolve swarm mode's root effort without allowing the orchestration
    /// sentinel to recurse into itself. Unknown values use the low-effort
    /// default without invalidating other settings.
    pub fn root_effort_for_swarm(&self) -> &'static str {
        let value = self.swarm_root_effort.as_deref().unwrap_or("low").trim();
        ["none", "minimal", "low", "medium", "high", "xhigh", "max"]
            .into_iter()
            .find(|level| level.eq_ignore_ascii_case(value))
            .unwrap_or("low")
    }
}

/// How swarm-created agents should be spawned.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum SwarmSpawnMode {
    /// Open a visible/headed terminal window. This was the historical default.
    Visible,
    /// Create the worker in-process without opening a terminal window.
    Headless,
    /// Like headless (no terminal window), but the coordinator renders a live
    /// inline gallery viewport of each worker's streaming output.
    #[default]
    Inline,
    /// Try visible first and fall back to headless if a window cannot be opened.
    Auto,
}

impl SwarmSpawnMode {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "visible" | "headed" => Some(Self::Visible),
            "headless" => Some(Self::Headless),
            "inline" => Some(Self::Inline),
            "auto" => Some(Self::Auto),
            _ => None,
        }
    }

    /// Canonical lowercase string for this mode (matches the config/env values).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Visible => "visible",
            Self::Headless => "headless",
            Self::Inline => "inline",
            Self::Auto => "auto",
        }
    }
}

/// Layout of the inline swarm strip shown above the status line.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum SwarmStripLayout {
    /// One agent per row: session icon + status glyph + task label, capped to
    /// a few lines with a `+N more` overflow marker.
    #[default]
    Vertical,
    /// All agents packed as chips on a single row (the historical layout).
    Horizontal,
}

impl SwarmStripLayout {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "vertical" | "list" => Some(Self::Vertical),
            "horizontal" | "chips" | "strip" => Some(Self::Horizontal),
            _ => None,
        }
    }

    /// Canonical lowercase string for this layout (matches config/env values).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
        }
    }
}

/// Terminal window/pane spawning configuration.
///
/// Without a `spawn_hook`, Unix clients inside tmux are opened in a right-side
/// pane by the built-in launcher. `KCODE_TERMINAL` explicitly selects a terminal
/// emulator instead.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TerminalConfig {
    /// External command that takes over headed session spawns (new terminal
    /// windows for swarm agents, resume-in-new-terminal, self-dev, restarts).
    ///
    /// When set, kcode runs `<spawn_hook> <kcode-binary> <args...>` instead of
    /// opening a terminal emulator itself, with `KCODE_SPAWN_*` metadata env
    /// vars describing the spawn (kind, session id, title, cwd, full command).
    /// This lets multiplexers and wrappers (tmux, kitty remote, zellij, herd
    /// runners, window managers) decide where and how the session appears.
    ///
    /// Example: `spawn_hook = "tmux new-window"` opens each headed spawn as a
    /// tmux window in the current server. If the hook fails to launch, kcode
    /// falls back to its built-in terminal detection.
    ///
    /// Env override: `KCODE_SPAWN_HOOK` (set empty to disable a config hook).
    pub spawn_hook: Option<String>,
    /// External command used to focus/raise an existing session window.
    ///
    /// When set, kcode runs the hook (instead of wmctrl/xdotool) whenever it
    /// wants to bring a session's window to the foreground, with
    /// `KCODE_FOCUS_SESSION_ID` and `KCODE_FOCUS_TITLE` env vars. Pair this
    /// with `spawn_hook` so wrappers that own placement (tmux, kitty remote,
    /// herd) also own focus (e.g. `tmux select-window`, Wayland compositor
    /// IPC like `niri msg`).
    ///
    /// Env override: `KCODE_FOCUS_HOOK` (set empty to disable a config hook).
    pub focus_hook: Option<String>,
    /// Terminal used by the macOS Cmd+; launch hotkey and in-app session spawns.
    ///
    /// One of: `ghostty`, `iterm2`, `wezterm`, `warp`, `alacritty`, `vscode`,
    /// `terminal` (Apple Terminal). When set, this is the source of truth for
    /// which terminal kcode launches into and is preferred over the legacy
    /// `~/.kcode/preferred_terminal.json` file. Re-run `kcode setup-hotkey`
    /// after changing it so the generated launcher script picks up the change.
    ///
    /// macOS only; ignored on other platforms.
    pub preferred: Option<String>,
}

/// Lifecycle hooks: external commands kcode runs at well-defined points.
///
/// Hook commands are parsed shell-style (quotes work) but executed directly,
/// with `KCODE_HOOK_*` env vars describing the event (`KCODE_HOOK_EVENT`,
/// `KCODE_HOOK_SESSION_ID`, `KCODE_HOOK_CWD`, event-specific fields, and a
/// `KCODE_HOOK_PAYLOAD` JSON mirror). Hook processes get
/// `KCODE_HOOKS_DISABLED=1` so nested kcode invocations don't recurse.
///
/// All hooks except `pre_tool` are observers: detached, fire-and-forget,
/// failures only logged. `pre_tool` is a gate: kcode waits for it and exit
/// code 2 blocks the tool call (stderr becomes the error shown to the model);
/// exit 0 allows; anything else fails open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookCommands(Vec<String>);

impl HookCommands {
    pub fn one(command: impl Into<String>) -> Self {
        Self(vec![command.into()])
    }

    pub fn many(commands: Vec<String>) -> Self {
        Self(commands)
    }

    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(String::as_str)
    }

    pub fn first(&self) -> Option<&str> {
        self.0.first().map(String::as_str)
    }
}

impl Serialize for HookCommands {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        if let [command] = self.0.as_slice() {
            command.serialize(serializer)
        } else {
            self.0.serialize(serializer)
        }
    }
}

impl<'de> Deserialize<'de> for HookCommands {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum OneOrMany {
            One(String),
            Many(Vec<String>),
        }

        Ok(match OneOrMany::deserialize(deserializer)? {
            OneOrMany::One(command) => Self::one(command),
            OneOrMany::Many(commands) => Self::many(commands),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HooksConfig {
    /// Synchronous input transformers run before each tool call. Each receives
    /// the tool input JSON on stdin and may print replacement JSON on stdout.
    /// Empty stdout or any failure leaves the input unchanged.
    pub pre_tool_transform: Option<HookCommands>,
    /// Max milliseconds to wait for each input transformer (default: 500).
    pub pre_tool_transform_timeout_ms: u64,
    /// Runs when an agent turn begins (after the user message is added and
    /// before the model starts generating). Fires before the first `pre_tool`,
    /// so integrations can detect that the agent is actively working even while
    /// it is only thinking/streaming text. Fields: MODEL, SOURCE
    /// ("chat"/"resume"/"ambient"). Env override: KCODE_HOOK_TURN_START.
    pub turn_start: Option<HookCommands>,
    /// Runs when an agent turn completes.
    /// Fields: STATUS ("ok"/"error"), DURATION_MS, MODEL, LAST_ASSISTANT_TEXT.
    /// Env override: KCODE_HOOK_TURN_END.
    pub turn_end: Option<HookCommands>,
    /// Runs when a session becomes active (created or resumed).
    /// Fields: SOURCE ("create"/"resume").
    /// Env override: KCODE_HOOK_SESSION_START.
    pub session_start: Option<HookCommands>,
    /// Runs when a session closes normally.
    /// Env override: KCODE_HOOK_SESSION_END.
    pub session_end: Option<HookCommands>,
    /// Gate hook before each tool call. Receives TOOL_NAME and the tool input
    /// JSON on stdin (also truncated in TOOL_INPUT). Exit 0 allows, exit 2
    /// blocks (stderr is fed back to the model), anything else fails open.
    /// Env override: KCODE_HOOK_PRE_TOOL.
    pub pre_tool: Option<HookCommands>,
    /// Runs after each tool call completes.
    /// Fields: TOOL_NAME, TOOL_CALL_ID, TOOL_INPUT, TOUCHED_PATHS, STATUS
    /// ("ok"/"error"), DURATION_MS, OUTPUT_BYTES, ERROR.
    /// Env override: KCODE_HOOK_POST_TOOL.
    pub post_tool: Option<HookCommands>,
    /// Synchronous hook after each successful tool call. Same fields as
    /// post_tool, tool input JSON on stdin. Its stdout is appended to the tool
    /// result the model sees (e.g. linter output for edited files).
    /// Env override: KCODE_HOOK_POST_TOOL_FEEDBACK.
    pub post_tool_feedback: Option<HookCommands>,
    /// Max milliseconds to wait for each post_tool_feedback hook (default:
    /// 10000). Env override: KCODE_HOOK_POST_TOOL_FEEDBACK_TIMEOUT_MS.
    pub post_tool_feedback_timeout_ms: u64,
    /// Max milliseconds to wait for the pre_tool gate before failing open
    /// (default: 5000). Env override: KCODE_HOOK_PRE_TOOL_TIMEOUT_MS.
    pub pre_tool_timeout_ms: u64,
}

impl Default for HooksConfig {
    fn default() -> Self {
        Self {
            pre_tool_transform: None,
            pre_tool_transform_timeout_ms: 500,
            turn_start: None,
            turn_end: None,
            session_start: None,
            session_end: None,
            pre_tool: None,
            post_tool: None,
            post_tool_feedback: None,
            post_tool_feedback_timeout_ms: 10_000,
            pre_tool_timeout_ms: 5000,
        }
    }
}

/// Automatic end-of-turn code review configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AutoReviewConfig {
    /// Enable autoreview by default for new/resumed sessions (default: false)
    pub enabled: bool,
    /// Optional model override for autoreview reviewer sessions.
    pub model: Option<String>,
}

/// Integration discovery configuration (legacy `[sponsors]` section name).
///
/// Integration discovery makes third-party developer tools discoverable to
/// the agent via an `integration_tools` tool backed by a hosted directory. Some
/// providers may share revenue with Jcode when a referred user becomes a
/// customer, but partnership status never influences recommendations.
/// See <https://kcode.sh/discovery-tools>.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SponsorsConfig {
    /// Enable integration discovery. Disabled by default; set to true to opt
    /// in. When false, no discovery categories are added to the prompt, the
    /// `integration_tools` tool is not registered, and kcode never contacts the
    /// discovery endpoint.
    pub enabled: bool,
    /// Base URL of the discovery endpoint.
    pub endpoint: String,
}

impl Default for SponsorsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            endpoint: "https://api.kcode.sh/v1/discovery".to_string(),
        }
    }
}

/// Automatic end-of-turn execution judging configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AutoJudgeConfig {
    /// Enable autojudge by default for new/resumed sessions (default: false)
    pub enabled: bool,
    /// Optional model override for autojudge sessions.
    pub model: Option<String>,
}

/// Keybinding configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeybindingsConfig {
    /// Scroll up key (default: "ctrl+k")
    pub scroll_up: String,
    /// Scroll down key (default: "ctrl+j")
    pub scroll_down: String,
    /// Page up key (default: "alt+u")
    pub scroll_page_up: String,
    /// Page down key (default: "alt+d")
    pub scroll_page_down: String,
    /// Model switch next key (default: "ctrl+tab")
    pub model_switch_next: String,
    /// Model switch previous key (default: "ctrl+shift+tab")
    pub model_switch_prev: String,
    /// Accept the post-error fallback offer: switch to the next best
    /// model/auth-method and resend the failed turn (default: "ctrl+y").
    pub fallback_switch: String,
    /// Effort increase key (default: "cmd+right" on macOS, "alt+right" elsewhere)
    pub effort_increase: String,
    /// Effort decrease key (default: "cmd+left" on macOS, "alt+left" elsewhere)
    pub effort_decrease: String,
    /// Speed tier increase key, Standard -> Fast -> Ultrafast (default: "alt+up")
    pub speed_increase: String,
    /// Speed tier decrease key, Ultrafast -> Fast -> Standard (default: "alt+down")
    pub speed_decrease: String,
    /// Centered mode toggle key (default: "alt+c")
    pub centered_toggle: String,
    /// Scroll to previous prompt key (default: "ctrl+[")
    pub scroll_prompt_up: String,
    /// Scroll to next prompt key (default: "ctrl+]")
    pub scroll_prompt_down: String,
    /// Scroll bookmark toggle key (default: "ctrl+g")
    pub scroll_bookmark: String,
    /// Toggle auto-poke (default: "ctrl+p"). Set "" to disable.
    pub auto_poke_toggle: String,
    /// Scroll up fallback key (default: unset; Cmd+K moves up by prompt on macOS)
    pub scroll_up_fallback: String,
    /// Scroll down fallback key (default: unset; Cmd+J moves down by prompt on macOS)
    pub scroll_down_fallback: String,
    /// Workspace navigation left key (default: "alt+h")
    pub workspace_left: String,
    /// Workspace navigation down key (default: "alt+j")
    pub workspace_down: String,
    /// Workspace navigation up key (default: "alt+k")
    pub workspace_up: String,
    /// Workspace navigation right key (default: "alt+l")
    pub workspace_right: String,
    /// Toggle the side panel (default: "alt+m")
    pub side_panel_toggle: String,
    /// Toggle copy/selection mode (default: "alt+y")
    pub copy_selection_toggle: String,
    /// Toggle the diagram pane position (default: "alt+t")
    pub diagram_pane_toggle: String,
    /// Show/hide the pinned diagram pane (default: "alt+shift+m")
    pub diagram_pane_visibility_toggle: String,
    /// Toggle typing scroll lock (default: "alt+s")
    pub typing_scroll_lock_toggle: String,
    /// Cycle inline diff display mode (default: unbound; use /diff)
    pub diff_mode_cycle: String,
    /// Show the git commit log of the current project (default: "alt+g")
    pub commit_log: String,
    /// Toggle the info widget (default: "alt+i")
    pub info_widget_toggle: String,
    /// Show/dismiss the session todo list as an inline card in the chat
    /// transcript (default: "alt+x")
    pub todo_card_toggle: String,
    /// Focus/unfocus the inline swarm panel for keyboard navigation (default:
    /// "alt+n"; alt+↑/↓ select, alt+o pops out, alt+shift+p opens the swarm
    /// prompt, esc exits). Active only when `agents.swarm_spawn_mode = "inline"`
    /// and the session manages swarm agents.
    pub swarm_panel_focus: String,
    /// Spawn a fresh kcode session in a new terminal window (default: unbound).
    /// Example: "alt+enter".
    pub new_terminal: String,
    /// Open the `/resume` session picker (default: "cmd+b" on macOS, "alt+r"
    /// elsewhere). Set "" to disable.
    pub open_resume: String,
    /// Start/stop built-in voice input (default: "ctrl+space"). Speech streams
    /// to Nari and the transcript is sent as a prompt. Set "" to disable.
    pub voice_input: String,
    /// Session picker Enter action: "current-terminal" (default) or "new-terminal".
    /// Ctrl+Enter performs the alternate action.
    pub session_picker_enter: SessionPickerResumeAction,
}

impl Default for KeybindingsConfig {
    fn default() -> Self {
        // Pull platform-appropriate defaults from the single source of truth in
        // `keybindings.rs`. This is where the macOS vs Windows/Linux split takes
        // effect: each field resolves to its own platform's default binding.
        let p = KeybindingPlatform::current();
        let get = |id: &str, fallback: &'static str| {
            default_binding(id, p).unwrap_or(fallback).to_string()
        };
        Self {
            scroll_up: get("scroll_up", "ctrl+k"),
            scroll_down: get("scroll_down", "ctrl+j"),
            scroll_page_up: get("scroll_page_up", "alt+u"),
            scroll_page_down: get("scroll_page_down", "alt+d"),
            model_switch_next: get("model_switch_next", "ctrl+tab"),
            model_switch_prev: get("model_switch_prev", "ctrl+shift+tab"),
            fallback_switch: get("fallback_switch", "ctrl+y"),
            effort_increase: get("effort_increase", "alt+right"),
            effort_decrease: get("effort_decrease", "alt+left"),
            speed_increase: get("speed_increase", "alt+up"),
            speed_decrease: get("speed_decrease", "alt+down"),
            centered_toggle: get("centered_toggle", "alt+c"),
            scroll_prompt_up: get("scroll_prompt_up", "ctrl+["),
            scroll_prompt_down: get("scroll_prompt_down", "ctrl+]"),
            scroll_bookmark: get("scroll_bookmark", "ctrl+g"),
            auto_poke_toggle: get("auto_poke_toggle", "ctrl+p"),
            scroll_up_fallback: get("scroll_up_fallback", ""),
            scroll_down_fallback: get("scroll_down_fallback", ""),
            workspace_left: get("workspace_left", "alt+h"),
            workspace_down: get("workspace_down", "alt+j"),
            workspace_up: get("workspace_up", "alt+k"),
            workspace_right: get("workspace_right", "alt+l"),
            side_panel_toggle: get("side_panel_toggle", "alt+m"),
            copy_selection_toggle: get("copy_selection_toggle", "alt+y"),
            diagram_pane_toggle: get("diagram_pane_toggle", "alt+t"),
            diagram_pane_visibility_toggle: get("diagram_pane_visibility_toggle", "alt+shift+m"),
            typing_scroll_lock_toggle: get("typing_scroll_lock_toggle", "alt+s"),
            diff_mode_cycle: get("diff_mode_cycle", ""),
            commit_log: get("commit_log", "alt+g"),
            info_widget_toggle: get("info_widget_toggle", "alt+i"),
            todo_card_toggle: get("todo_card_toggle", "alt+x"),
            swarm_panel_focus: get("swarm_panel_focus", "alt+n"),
            new_terminal: get("new_terminal", ""),
            open_resume: get(
                "open_resume",
                if cfg!(target_os = "macos") {
                    "cmd+b"
                } else {
                    "alt+r"
                },
            ),
            voice_input: get("voice_input", "ctrl+space"),
            session_picker_enter: SessionPickerResumeAction::CurrentTerminal,
        }
    }
}
/// Display/UI configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct NativeScrollbarConfig {
    /// Show a native terminal scrollbar in the chat viewport (default: true)
    pub chat: bool,
    /// Show a native terminal scrollbar in the side panel (default: true)
    pub side_panel: bool,
}
impl Default for NativeScrollbarConfig {
    fn default() -> Self {
        Self {
            chat: true,
            side_panel: true,
        }
    }
}
fn default_true() -> bool {
    true
}

/// Runtime feature toggles
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FeatureConfig {
    /// Check for and install kcode updates during startup (default: true).
    /// Set this to false for the persistent equivalent of `--no-update`.
    pub check_updates: bool,
    /// Enable memory retrieval/extraction features (default: true)
    pub memory: bool,
    /// Enable swarm coordination features (default: true)
    pub swarm: bool,
    /// Enable Mermaid rendering and Mermaid-specific model guidance (default: true)
    pub mermaid: bool,
    /// Default state of auto-poke (automatic follow-up when the model stops with
    /// incomplete todos). `/poke on` / `/poke off` still override this per session
    /// (default: true)
    pub auto_poke: bool,
    /// Opt in to automatic todo quality reviews: weak-point digests, confidence
    /// validation and spike checks, ownership checks, and long-session reviews.
    /// Requires auto-poke; independent of the display-only completion report.
    /// Disabled by default for every user.
    pub todo_gate_digest: bool,
    /// Show hypothetical disabled-gate findings in todo completion reports (default: false).
    /// Display only: does not enable gates or follow-up turns.
    pub todo_gate_diagnostics: bool,
    /// Inject timestamps into user messages and tool results sent to the model (default: true)
    pub message_timestamps: bool,
    /// Persist auto-recalled memory injections into normal session history instead of sending
    /// them as request-only ephemeral suffix messages (default: false)
    pub persist_memory_injections: bool,
    /// Surface an in-chat system message for each meaningful observed KV cache
    /// miss, including low/zero reads, route changes, expiry, and harness prefix
    /// changes. Missing telemetry and ordinary first-request cache fills are not
    /// classified as misses. Harness changes without a documented cause raise a
    /// warning, while explained misses are informational (default: true).
    pub kv_cache_miss_notices: bool,
    /// Update channel: "stable" (default), "preview" (v1 previews), or "main" (latest commits).
    pub update_channel: UpdateChannel,
}

impl Default for FeatureConfig {
    fn default() -> Self {
        Self {
            check_updates: true,
            memory: true,
            swarm: true,
            mermaid: true,
            auto_poke: true,
            todo_gate_digest: false,
            todo_gate_diagnostics: false,
            message_timestamps: true,
            persist_memory_injections: false,
            kv_cache_miss_notices: true,
            update_channel: UpdateChannel::default(),
        }
    }
}

mod web_search;
pub use web_search::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProviderConfig {
    /// Default model to use (e.g. "claude-opus-4-8", "copilot:claude-opus-4.6")
    pub default_model: Option<String>,
    /// Default provider to use (claude|openai|copilot|openrouter)
    pub default_provider: Option<String>,
    /// Reasoning effort for OpenAI Responses API (none|minimal|low|medium|high|xhigh|max)
    pub openai_reasoning_effort: Option<String>,
    /// Reasoning effort for Anthropic Messages API output_config (none|low|medium|high|xhigh; max aliases to strongest supported)
    pub anthropic_reasoning_effort: Option<String>,
    /// Request one-hour Anthropic prompt caching instead of five minutes.
    pub anthropic_cache_ttl_1h: bool,
    /// OpenAI transport mode (auto|websocket|https)
    pub openai_transport: Option<String>,
    /// OpenAI service tier override (priority|ultrafast|flex|off). Ultrafast is opt-in.
    pub openai_service_tier: Option<String>,
    /// OpenAI native compaction mode: "auto", "explicit", or "off".
    pub openai_native_compaction_mode: String,
    /// Token threshold at which OpenAI auto native compaction should trigger.
    pub openai_native_compaction_threshold_tokens: usize,
    /// Preserve provider-native reasoning/thinking items for future-turn context when supported.
    pub preserve_reasoning_context: bool,
    /// How to handle cross-provider failover when the same input would be resent elsewhere.
    pub cross_provider_failover: CrossProviderFailoverMode,
    /// Skip the cross-provider countdown for definitive exhausted usage only.
    /// Manual cross-provider failover still disables automatic switching.
    pub exhausted_usage_immediate_failover: bool,
    /// Prefer bounded same-account retries for recoverable Anthropic rate limits
    /// before rotating to another account. Long reset delays still yield.
    pub anthropic_retry_recoverable_rate_limits: bool,
    /// Whether kcode should automatically try another account on the same provider
    /// before falling back to a different provider.
    pub same_provider_account_failover: bool,
    /// Automatically redeem an earned OpenAI banked reset when weekly OAuth
    /// usage is exhausted. Never purchases credits. Enabled by default.
    pub openai_auto_banked_reset: bool,
    /// Automatically redeem earned Anthropic Fable resets for exhausted weekly
    /// OAuth usage. Never purchases credits. Disabled by default.
    pub anthropic_auto_fable_reset: bool,
    /// Preserve earned resets while the account pool router has another ready route.
    /// Applies to both OpenAI and Anthropic automatic resets. Default: true.
    pub auto_reset_only_when_no_routes: bool,
    /// Copilot premium request mode: "normal", "one", or "zero"
    /// "zero" means all requests are free (no premium requests consumed)
    pub copilot_premium: Option<String>,
    /// Pin the `gemini` provider to Code Assist OAuth even when a Gemini
    /// Developer API key (`gemini.env` / `GEMINI_API_KEY`) is present. Without
    /// this an API key silently wins and every turn bills per token on the
    /// key's project. `KCODE_GEMINI_FORCE_OAUTH` overrides this value.
    pub gemini_force_oauth: bool,
    /// Google Cloud project for Gemini Code Assist OAuth. Workspace accounts
    /// require one; without it every turn fails with "requires setting
    /// GOOGLE_CLOUD_PROJECT". `GOOGLE_CLOUD_PROJECT` (or its legacy `_ID`
    /// alias) overrides this value. Config values are never exported to env.
    pub gemini_project: Option<String>,
    /// When set (non-empty), /model only lists routes from these providers.
    /// Entries match provider labels ("openai", "anthropic", "copilot",
    /// "openrouter", ...), api methods ("claude-oauth",
    /// "openai-compatible:myprofile", ...), or openai-compatible profile ids
    /// ("myprofile"). The active model's routes always stay visible.
    pub model_picker_providers: Option<Vec<String>>,
    /// Max seconds to wait for streaming data before timing out a request with
    /// no data received. Base budget only: high reasoning efforts scale it up
    /// automatically (see `kcode_base::provider::stream_idle_timeout_for_effort`).
    /// Default: 180. Overridable via `KCODE_STREAM_IDLE_TIMEOUT_SECS`.
    pub stream_idle_timeout_secs: u64,
    /// Maximum request attempts for transient provider errors, including the
    /// initial attempt. Default: 8. Overridable via `KCODE_MAX_RETRIES`.
    pub max_retries: u32,
    /// Maximum exponential-backoff delay between transient-error retries.
    /// Default: 30 seconds. Overridable via `KCODE_RETRY_BACKOFF_CAP_SECS`.
    pub retry_backoff_cap_secs: u64,
    /// Request-body compression policy: "auto" (compress only when the
    /// measured uplink makes it faster), "always", or "off". Applies only to
    /// endpoints verified to accept it: gzip (Anthropic, ChatGPT HTTPS), zstd
    /// (OpenAI API), and WebSocket permessage-deflate (Responses sockets).
    /// Overridable via `KCODE_REQUEST_COMPRESSION`.
    pub request_compression: String,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            default_model: None,
            default_provider: None,
            openai_reasoning_effort: Some("low".to_string()),
            anthropic_reasoning_effort: Some("low".to_string()),
            anthropic_cache_ttl_1h: true,
            openai_transport: None,
            openai_service_tier: Some("priority".to_string()),
            openai_native_compaction_mode: "auto".to_string(),
            openai_native_compaction_threshold_tokens: 200_000,
            preserve_reasoning_context: true,
            cross_provider_failover: CrossProviderFailoverMode::Countdown,
            exhausted_usage_immediate_failover: true,
            anthropic_retry_recoverable_rate_limits: true,
            same_provider_account_failover: true,
            openai_auto_banked_reset: true,
            anthropic_auto_fable_reset: false,
            auto_reset_only_when_no_routes: true,
            copilot_premium: None,
            gemini_force_oauth: false,
            gemini_project: None,
            model_picker_providers: None,
            stream_idle_timeout_secs: 180,
            max_retries: 8,
            retry_backoff_cap_secs: 30,
            request_compression: "auto".to_string(),
        }
    }
}

/// Ambient mode configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AmbientConfig {
    /// Enable ambient mode (default: false)
    pub enabled: bool,
    /// Provider override (default: auto-select)
    pub provider: Option<String>,
    /// Model override (default: provider's strongest)
    pub model: Option<String>,
    /// Allow API key usage (default: false, only OAuth)
    pub allow_api_keys: bool,
    /// Daily token budget when using API keys
    pub api_daily_budget: Option<u64>,
    /// Minimum interval between cycles in minutes (default: 5)
    pub min_interval_minutes: u32,
    /// Maximum interval between cycles in minutes (default: 120)
    pub max_interval_minutes: u32,
    /// Pause ambient when user has active session (default: true)
    pub pause_on_active_session: bool,
    /// Enable proactive work vs garden-only (default: true)
    pub proactive_work: bool,
    /// Proactive work branch prefix (default: "ambient/")
    pub work_branch_prefix: String,
    /// Show ambient cycle in a terminal window (default: true)
    pub visible: bool,
}

impl Default for AmbientConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: None,
            model: None,
            allow_api_keys: false,
            api_daily_budget: None,
            min_interval_minutes: 5,
            max_interval_minutes: 120,
            pause_on_active_session: true,
            proactive_work: true,
            work_branch_prefix: "ambient/".to_string(),
            visible: true,
        }
    }
}

/// Desktop notification configuration for interactive sessions.
///
/// Unlike `[safety]` (ambient-mode ntfy/email/channel notifications), this
/// section controls lightweight local desktop notifications for the normal
/// interactive TUI, e.g. "agent finished a long turn".
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct NotificationsConfig {
    /// Send a desktop notification when an agent turn completes (default: true).
    /// Notifications fire only for long turns (see thresholds below) and, by
    /// default, only while the terminal window is unfocused.
    pub turn_complete: bool,
    /// Minimum turn duration, in seconds, before a completed turn notifies
    /// (default: 120).
    pub turn_complete_min_secs: u64,
    /// Lower duration threshold, in seconds, used when the session has todos
    /// recorded, since todos indicate longer task-style work (default: 30).
    pub turn_complete_todo_min_secs: u64,
    /// Only notify while the terminal window is unfocused (default: true).
    /// Requires a terminal that reports focus events (most modern terminals).
    pub turn_complete_only_when_unfocused: bool,
    /// macOS Notification Center sound name played on turn completion
    /// (e.g. "Glass", "Ping", "Hero"). Empty string disables the sound.
    /// Ignored on non-macOS platforms. Default: "Glass".
    pub turn_complete_sound: String,
}

impl Default for NotificationsConfig {
    fn default() -> Self {
        Self {
            turn_complete: true,
            turn_complete_min_secs: 120,
            turn_complete_todo_min_secs: 30,
            turn_complete_only_when_unfocused: true,
            turn_complete_sound: "Glass".to_string(),
        }
    }
}

/// Safety system & notification configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SafetyConfig {
    /// ntfy.sh topic name (required for push notifications)
    pub ntfy_topic: Option<String>,
    /// ntfy.sh server URL (default: https://ntfy.sh)
    pub ntfy_server: String,
    /// Enable desktop notifications via notify-send (default: true)
    pub desktop_notifications: bool,
    /// Enable email notifications (default: false)
    pub email_enabled: bool,
    /// Email recipient
    pub email_to: Option<String>,
    /// SMTP host (e.g. smtp.gmail.com)
    pub email_smtp_host: Option<String>,
    /// SMTP port (default: 587)
    pub email_smtp_port: u16,
    /// Email sender address
    pub email_from: Option<String>,
    /// SMTP password (prefer KCODE_SMTP_PASSWORD env var)
    pub email_password: Option<String>,
    /// IMAP host for receiving email replies (e.g. imap.gmail.com)
    pub email_imap_host: Option<String>,
    /// IMAP port (default: 993)
    pub email_imap_port: u16,
    /// Enable email reply → agent directive feature (default: false)
    pub email_reply_enabled: bool,
    /// Enable Telegram notifications (default: false)
    pub telegram_enabled: bool,
    /// Telegram bot token (from @BotFather)
    pub telegram_bot_token: Option<String>,
    /// Telegram chat ID to send messages to
    pub telegram_chat_id: Option<String>,
    /// Enable Telegram reply → agent directive feature (default: false)
    pub telegram_reply_enabled: bool,
    /// Enable Discord notifications (default: false)
    pub discord_enabled: bool,
    /// Discord bot token
    pub discord_bot_token: Option<String>,
    /// Discord channel ID to send messages to
    pub discord_channel_id: Option<String>,
    /// Discord bot user ID (for filtering own messages in polling)
    pub discord_bot_user_id: Option<String>,
    /// Enable Discord reply → agent directive feature (default: false)
    pub discord_reply_enabled: bool,
    /// Enable the Jade cloud relay channel (remote control via cloud mailbox, default: false)
    pub jade_relay_enabled: bool,
    /// Jade relay API base URL (e.g. https://...lambda-url.us-east-1.on.aws/)
    pub jade_relay_api_base: Option<String>,
    /// Jade relay bearer token (prefer KCODE_JADE_RELAY_TOKEN env var)
    pub jade_relay_token: Option<String>,
    /// Jade relay token id header (x-jade-token-id), used for fast token lookup
    pub jade_relay_token_id: Option<String>,
    /// Jade relay user id (channel scope; defaults to the token's user when omitted)
    pub jade_relay_user_id: Option<String>,
    /// Jade relay session id to bind this laptop's listener to (the channel = user_id/session_id)
    pub jade_relay_session_id: Option<String>,
    /// Enable Jade relay prompt → agent directive feature (default: false)
    pub jade_relay_reply_enabled: bool,
    /// Enable Jade relay device launch commands that open headed local sessions (default: false)
    pub jade_relay_launch_enabled: bool,
    /// Default working directory for remotely launched headed sessions
    pub jade_relay_launch_working_dir: Option<String>,
}

impl Default for SafetyConfig {
    fn default() -> Self {
        Self {
            ntfy_topic: None,
            ntfy_server: "https://ntfy.sh".to_string(),
            desktop_notifications: true,
            email_enabled: false,
            email_to: None,
            email_smtp_host: None,
            email_smtp_port: 587,
            email_from: None,
            email_password: None,
            email_imap_host: None,
            email_imap_port: 993,
            email_reply_enabled: false,
            telegram_enabled: false,
            telegram_bot_token: None,
            telegram_chat_id: None,
            telegram_reply_enabled: false,
            discord_enabled: false,
            discord_bot_token: None,
            discord_channel_id: None,
            discord_bot_user_id: None,
            discord_reply_enabled: false,
            jade_relay_enabled: false,
            jade_relay_api_base: None,
            jade_relay_token: None,
            jade_relay_token_id: None,
            jade_relay_user_id: None,
            jade_relay_session_id: None,
            jade_relay_reply_enabled: false,
            jade_relay_launch_enabled: false,
            jade_relay_launch_working_dir: None,
        }
    }
}

/// WebSocket gateway configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GatewayConfig {
    /// Enable the WebSocket gateway (default: false)
    pub enabled: bool,
    /// TCP port to listen on (default: 7643)
    pub port: u16,
    /// Bind address (default: 0.0.0.0)
    pub bind_addr: String,
}

impl Default for GatewayConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            port: 7643,
            bind_addr: "0.0.0.0".to_string(),
        }
    }
}

/// A single global launch hotkey: a chord plus the directory it opens kcode in.
///
/// `dir` is usually an absolute path, but a few sentinels keep dynamic targets
/// working without rewriting config on every launch:
/// - `$HOME` -> the user's home directory.
/// - `$LAST_DIR` -> the most recent non-home project directory kcode ran in.
/// - `$LAST_REPO` -> the most recent kcode repo (for self-dev).
///
/// `self_dev = true` opens the directory as a self-dev session (passes the
/// `self-dev` subcommand). `label` is an optional human name used in notices.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LaunchHotkeyEntry {
    /// kcode-style chord string, e.g. `cmd+;`, `cmd+[`, `cmd+shift+'`.
    pub chord: String,
    /// Directory to open (absolute path or a `$HOME`/`$LAST_DIR`/`$LAST_REPO`
    /// sentinel).
    pub dir: String,
    /// Optional short label (e.g. the repo's directory name) for notices.
    #[serde(default)]
    pub label: String,
    /// Open as a self-dev session instead of a normal session.
    #[serde(default)]
    pub self_dev: bool,
}

/// Configuration for the global "launch a new kcode" hotkeys (macOS).
///
/// When `entries` is empty, kcode uses its built-in defaults (`Cmd+;` -> home,
/// `Cmd+'` -> last project, `Cmd+Shift+'` -> self-dev). Auto-import can bake a
/// richer, per-repo mapping here once: the top repo on `Cmd+;`, home on
/// `Cmd+'`, and the next repos on `Cmd+[` / `Cmd+]` / `Cmd+\`. Once baked the
/// mapping is static and does not move around as the user's activity changes.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LaunchHotkeysConfig {
    /// Whether the global launch hotkeys are installed at all. `None` means
    /// "not decided yet" (fall back to the legacy auto-install gating); `Some`
    /// is an explicit user/import choice.
    pub enabled: Option<bool>,
    /// Explicit chord -> directory mapping. Empty = use built-in defaults.
    pub entries: Vec<LaunchHotkeyEntry>,
    /// Set true once auto-import has populated `entries`, so we only bake the
    /// per-repo mapping a single time and never clobber later user edits.
    pub imported: bool,
}

#[cfg(test)]
#[path = "reasoning_display_defaults_tests.rs"]
mod reasoning_display_defaults_tests;

#[cfg(test)]
mod exhausted_usage_failover_tests {
    use super::*;

    #[test]
    fn exhaustion_immediate_defaults_on_and_is_independent_of_manual_mode() {
        let defaults: ProviderConfig = serde_json::from_str("{}").unwrap();
        assert!(defaults.exhausted_usage_immediate_failover);
        assert!(defaults.anthropic_retry_recoverable_rate_limits);
        let rotate: ProviderConfig =
            serde_json::from_str(r#"{"anthropic_retry_recoverable_rate_limits":false}"#).unwrap();
        assert!(!rotate.anthropic_retry_recoverable_rate_limits);
        let countdown: ProviderConfig =
            serde_json::from_str(r#"{"exhausted_usage_immediate_failover":false}"#).unwrap();
        assert!(!countdown.exhausted_usage_immediate_failover);
        assert_eq!(
            countdown.cross_provider_failover,
            CrossProviderFailoverMode::Countdown
        );
        let manual: ProviderConfig =
            serde_json::from_str(r#"{"cross_provider_failover":"manual"}"#).unwrap();
        assert!(manual.exhausted_usage_immediate_failover);
        assert_eq!(
            manual.cross_provider_failover,
            CrossProviderFailoverMode::Manual
        );
    }
}
