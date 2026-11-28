use super::*;

impl Config {
    /// Apply environment variable overrides.
    ///
    /// Public so crates outside `kcode-base` (notably `kcode-app-core`, and its
    /// integration tests) can reproduce exactly what the config loader does
    /// instead of re-implementing env parsing.
    #[expect(
        clippy::collapsible_if,
        reason = "Environment override parsing is intentionally explicit and grouped by config area"
    )]
    pub fn apply_env_overrides(&mut self) {
        if let Ok(value) = std::env::var("KCODE_BROWSER_HANDOFF") {
            self.tools.browser_handoff = value == "1" || value.eq_ignore_ascii_case("true");
        }
        // Server/operator behavior
        if let Ok(v) = std::env::var("KCODE_WAKE_MODE")
            && let Some(parsed) = WakeMode::parse(&v)
        {
            self.server.wake_mode = parsed;
        }

        // Keybindings
        if let Ok(v) = std::env::var("KCODE_SCROLL_UP_KEY") {
            self.keybindings.scroll_up = v;
        }
        if let Ok(v) = std::env::var("KCODE_SCROLL_DOWN_KEY") {
            self.keybindings.scroll_down = v;
        }
        if let Ok(v) = std::env::var("KCODE_SCROLL_PAGE_UP_KEY") {
            self.keybindings.scroll_page_up = v;
        }
        if let Ok(v) = std::env::var("KCODE_SCROLL_PAGE_DOWN_KEY") {
            self.keybindings.scroll_page_down = v;
        }
        if let Ok(v) = std::env::var("KCODE_MODEL_SWITCH_KEY") {
            self.keybindings.model_switch_next = v;
        }
        if let Ok(v) = std::env::var("KCODE_MODEL_SWITCH_PREV_KEY") {
            self.keybindings.model_switch_prev = v;
        }
        if let Ok(v) = std::env::var("KCODE_EFFORT_INCREASE_KEY") {
            self.keybindings.effort_increase = v;
        }
        if let Ok(v) = std::env::var("KCODE_EFFORT_DECREASE_KEY") {
            self.keybindings.effort_decrease = v;
        }
        if let Ok(v) = std::env::var("KCODE_SPEED_INCREASE_KEY") {
            self.keybindings.speed_increase = v;
        }
        if let Ok(v) = std::env::var("KCODE_SPEED_DECREASE_KEY") {
            self.keybindings.speed_decrease = v;
        }
        if let Ok(v) = std::env::var("KCODE_CENTERED_TOGGLE_KEY") {
            self.keybindings.centered_toggle = v;
        }
        if let Ok(v) = std::env::var("KCODE_SCROLL_PROMPT_UP_KEY") {
            self.keybindings.scroll_prompt_up = v;
        }
        if let Ok(v) = std::env::var("KCODE_SCROLL_PROMPT_DOWN_KEY") {
            self.keybindings.scroll_prompt_down = v;
        }
        if let Ok(v) = std::env::var("KCODE_SCROLL_BOOKMARK_KEY") {
            self.keybindings.scroll_bookmark = v;
        }
        if let Ok(v) = std::env::var("KCODE_SCROLL_UP_FALLBACK_KEY") {
            self.keybindings.scroll_up_fallback = v;
        }
        if let Ok(v) = std::env::var("KCODE_SCROLL_DOWN_FALLBACK_KEY") {
            self.keybindings.scroll_down_fallback = v;
        }
        if let Ok(v) = std::env::var("KCODE_WORKSPACE_LEFT_KEY") {
            self.keybindings.workspace_left = v;
        }
        if let Ok(v) = std::env::var("KCODE_WORKSPACE_DOWN_KEY") {
            self.keybindings.workspace_down = v;
        }
        if let Ok(v) = std::env::var("KCODE_WORKSPACE_UP_KEY") {
            self.keybindings.workspace_up = v;
        }
        if let Ok(v) = std::env::var("KCODE_WORKSPACE_RIGHT_KEY") {
            self.keybindings.workspace_right = v;
        }
        if let Ok(v) = std::env::var("KCODE_SIDE_PANEL_TOGGLE_KEY") {
            self.keybindings.side_panel_toggle = v;
        }
        if let Ok(v) = std::env::var("KCODE_COPY_SELECTION_TOGGLE_KEY") {
            self.keybindings.copy_selection_toggle = v;
        }
        if let Ok(v) = std::env::var("KCODE_DIAGRAM_PANE_TOGGLE_KEY") {
            self.keybindings.diagram_pane_toggle = v;
        }
        if let Ok(v) = std::env::var("KCODE_DIAGRAM_PANE_VISIBILITY_TOGGLE_KEY") {
            self.keybindings.diagram_pane_visibility_toggle = v;
        }
        if let Ok(v) = std::env::var("KCODE_TYPING_SCROLL_LOCK_TOGGLE_KEY") {
            self.keybindings.typing_scroll_lock_toggle = v;
        }
        if let Ok(v) = std::env::var("KCODE_DIFF_MODE_CYCLE_KEY") {
            self.keybindings.diff_mode_cycle = v;
        }
        if let Ok(v) = std::env::var("KCODE_COMMIT_LOG_KEY") {
            self.keybindings.commit_log = v;
        }
        if let Ok(v) = std::env::var("KCODE_INFO_WIDGET_TOGGLE_KEY") {
            self.keybindings.info_widget_toggle = v;
        }
        if let Ok(v) = std::env::var("KCODE_NEW_TERMINAL_KEY") {
            self.keybindings.new_terminal = v;
        }
        if let Ok(v) = std::env::var("KCODE_VOICE_INPUT_KEY") {
            self.keybindings.voice_input = v;
        }
        if let Ok(v) = std::env::var("KCODE_DICTATION_RECORDER") {
            self.dictation.recorder = v;
        }

        // Dictation
        if let Ok(v) = std::env::var("KCODE_DICTATION_COMMAND") {
            self.dictation.command = v;
        }
        if let Ok(v) = std::env::var("KCODE_DICTATION_MODE")
            && let Ok(mode) = toml::from_str::<crate::protocol::TranscriptMode>(&format!(
                "\"{}\"",
                v.trim().to_ascii_lowercase()
            ))
        {
            self.dictation.mode = mode;
        }
        if let Ok(v) = std::env::var("KCODE_DICTATION_KEY") {
            self.dictation.key = v;
        }
        if let Ok(v) = std::env::var("KCODE_DICTATION_TIMEOUT_SECS")
            && let Ok(parsed) = v.trim().parse::<u64>()
        {
            self.dictation.timeout_secs = parsed;
        }

        // Tools
        if let Ok(v) = std::env::var("KCODE_TOOL_PROFILE") {
            self.tools.profile = v;
        }
        if let Ok(v) = std::env::var("KCODE_TOOLS") {
            self.tools.enabled = parse_env_list(&v);
        }
        if let Ok(v) = std::env::var("KCODE_DISABLED_TOOLS") {
            self.tools.disabled = parse_env_list(&v);
        }
        if let Ok(v) = std::env::var("KCODE_DISABLE_BASE_TOOLS")
            && let Some(parsed) = parse_env_bool(&v)
        {
            self.tools.disable_base_tools = parsed;
        }
        if let Ok(v) = std::env::var("KCODE_MCP_TOOLS")
            && let Some(mode) = crate::config::McpToolsMode::parse(&v)
        {
            self.tools.mcp_tools = mode;
        }
        if let Ok(v) = std::env::var("KCODE_MCP_TOOLS_TOKEN_THRESHOLD")
            && let Ok(parsed) = v.trim().parse::<usize>()
        {
            self.tools.mcp_tools_token_threshold = parsed;
        }
        if let Ok(v) = std::env::var("KCODE_CODEMODE")
            && let Some(parsed) = parse_env_bool(&v)
        {
            self.tools.codemode = parsed;
        }

        // ACP adapter
        if let Ok(v) = std::env::var("KCODE_ACP_PROFILE") {
            let trimmed = v.trim().to_ascii_lowercase();
            if matches!(trimmed.as_str(), "standard" | "extended" | "full") {
                self.acp.profile = trimmed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_ACP_TOOL_PROFILE") {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                self.acp.tool_profile = trimmed.to_string();
            }
        }

        // Display
        if let Ok(v) = std::env::var("KCODE_DIFF_MODE") {
            match v.to_lowercase().as_str() {
                "off" | "none" | "0" | "false" => self.display.diff_mode = DiffDisplayMode::Off,
                "inline" | "on" | "1" | "true" => self.display.diff_mode = DiffDisplayMode::Inline,
                "full-inline" | "full_inline" | "fullinline" | "inline-full" | "inline_full"
                | "inlinefull" | "full" => {
                    self.display.diff_mode = DiffDisplayMode::FullInline;
                }
                "file" => self.display.diff_mode = DiffDisplayMode::File,
                _ => {}
            }
        } else if let Ok(v) = std::env::var("KCODE_SHOW_DIFFS")
            && let Some(parsed) = parse_env_bool(&v)
        {
            self.display.diff_mode = if parsed {
                DiffDisplayMode::Inline
            } else {
                DiffDisplayMode::Off
            };
        }
        if let Ok(v) = std::env::var("KCODE_PIN_IMAGES")
            && let Some(parsed) = parse_env_bool(&v)
        {
            self.display.pin_images = parsed;
        }
        if let Ok(v) = std::env::var("KCODE_PIN_TODOS")
            && let Some(parsed) = parse_env_bool(&v)
        {
            self.display.pin_todos = parsed;
        }
        if let Ok(v) = std::env::var("KCODE_DISPLAY_CENTERED") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.centered = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_QUEUE_MODE") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.queue_mode = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_AUTO_SERVER_RELOAD") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.auto_server_reload = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_MOUSE_CAPTURE") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.mouse_capture = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_DEBUG_SOCKET") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.debug_socket = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_NO_EMOJI")
            && let Some(parsed) = parse_env_bool(&v)
        {
            self.display.emoji = !parsed;
        }
        if let Ok(v) = std::env::var("KCODE_SHOW_THINKING") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.show_thinking = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_REASONING_DISPLAY") {
            if let Some(mode) = crate::config::ReasoningDisplayMode::parse(&v) {
                self.display.set_reasoning_display(mode);
            }
        }
        // A front-end default, applied only when the user has not made an
        // explicit choice. The desktop uses this so its transcript shows live
        // thinking out of the box without silently overriding config.
        if !self.display.has_explicit_reasoning_display()
            && let Ok(v) = std::env::var("KCODE_DEFAULT_REASONING_DISPLAY")
            && let Some(mode) = crate::config::ReasoningDisplayMode::parse(&v)
        {
            self.display.set_reasoning_display(mode);
        }
        if let Ok(v) = std::env::var("KCODE_MARKDOWN_SPACING") {
            match v.trim().to_lowercase().as_str() {
                "compact" => self.display.markdown_spacing = MarkdownSpacingMode::Compact,
                "document" | "doc" => {
                    self.display.markdown_spacing = MarkdownSpacingMode::Document;
                }
                _ => {}
            }
        }
        if let Ok(v) = std::env::var("KCODE_IDLE_ANIMATION") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.idle_animation = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_PROMPT_ENTRY_ANIMATION") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.prompt_entry_animation = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_DISABLED_ANIMATIONS") {
            self.display.disabled_animations = parse_env_list(&v);
        }
        if let Ok(v) = std::env::var("KCODE_ACTIVE_SESSIONS_MANAGER") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.active_sessions_manager = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_EXTERNAL_SESSIONS") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.external_sessions = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_RESUME_PROJECT_SCOPE") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.resume_project_scope = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_RESUME_TIME") {
            if let Some(parsed) = super::ResumeTimeMode::parse(&v) {
                self.display.resume_time = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_RESUME_OPEN_ELSEWHERE") {
            if let Some(parsed) = super::ResumeOpenElsewhere::parse(&v) {
                self.display.resume_open_elsewhere = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_PERFORMANCE") {
            let trimmed = v.trim().to_lowercase();
            if matches!(trimmed.as_str(), "auto" | "full" | "reduced" | "minimal") {
                self.display.performance = trimmed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_ANIMATION_FPS") {
            if let Ok(fps) = v.trim().parse::<u32>() {
                self.display.animation_fps = fps.clamp(1, 120);
            }
        }
        if let Ok(v) = std::env::var("KCODE_REDRAW_FPS") {
            if let Ok(fps) = v.trim().parse::<u32>() {
                self.display.redraw_fps = fps.clamp(1, 120);
            }
        }
        if let Ok(v) = std::env::var("KCODE_COPY_BADGE_ALT_LABEL") {
            self.display.copy_badge_alt_label = v;
        }
        if let Ok(v) = std::env::var("KCODE_COMPACT_NOTIFICATIONS") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.compact_notifications = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_SHOW_AGENTGREP_OUTPUT") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.show_agentgrep_output = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_SHOW_BASH_OUTPUT") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.show_bash_output = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_TOOL_CALL_DETAILS") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.tool_call_details = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_LATEX_RENDERING")
            && let Some(mode) = LatexRenderingMode::parse(&v)
        {
            self.display.latex_rendering = mode;
        }
        if let Ok(v) = std::env::var("KCODE_CHAT_NATIVE_SCROLLBAR") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.native_scrollbars.chat = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_SIDE_PANEL_NATIVE_SCROLLBAR") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.display.native_scrollbars.side_panel = parsed;
            }
        }

        // Features
        if let Ok(v) = std::env::var("KCODE_MEMORY_ENABLED") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.features.memory = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_SWARM_ENABLED") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.features.swarm = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_ENABLE_MERMAID") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.features.mermaid = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_CHECK_UPDATES") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.features.check_updates = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_AUTO_POKE") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.features.auto_poke = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_MESSAGE_TIMESTAMPS") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.features.message_timestamps = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_PERSIST_MEMORY_INJECTIONS") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.features.persist_memory_injections = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_KV_CACHE_MISS_NOTICES") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.features.kv_cache_miss_notices = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_UPDATE_CHANNEL")
            && let Some(channel) = UpdateChannel::parse(&v)
        {
            self.features.update_channel = channel;
        }

        // Agents (spawned helper sessions)
        if let Ok(v) = std::env::var("KCODE_SWARM_MODEL") {
            let trimmed = v.trim();
            self.agents.swarm_model = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };
        }
        if let Ok(v) = std::env::var("KCODE_SWARM_EFFORT") {
            let trimmed = v.trim();
            self.agents.swarm_effort = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };
        }
        if let Ok(value) = std::env::var("KCODE_SWARM_ROOT_EFFORT") {
            let value = value.trim();
            self.agents.swarm_root_effort = (!value.is_empty()).then(|| value.to_string());
        }
        if let Ok(v) = std::env::var("KCODE_SWARM_SPAWN_MODE") {
            if let Some(parsed) = SwarmSpawnMode::parse(&v) {
                self.agents.swarm_spawn_mode = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_SWARM_STRIP_LAYOUT") {
            if let Some(parsed) = SwarmStripLayout::parse(&v) {
                self.agents.swarm_strip_layout = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_SWARM_MAX_CONCURRENT_AGENTS") {
            if let Ok(parsed) = v.trim().parse::<usize>() {
                self.agents.swarm_max_concurrent_agents = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_SWARM_STALL_AFTER_SECS") {
            if let Ok(parsed) = v.trim().parse::<u64>() {
                self.agents.swarm_stall_after_secs = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_SWARM_STALL_NUDGE") {
            match v.trim().to_ascii_lowercase().as_str() {
                "1" | "true" | "yes" | "on" => self.agents.swarm_stall_nudge = true,
                "0" | "false" | "no" | "off" => self.agents.swarm_stall_nudge = false,
                _ => {}
            }
        }
        if let Ok(v) = std::env::var("KCODE_MALFORMED_TOOL_CALL_ROUNDS") {
            if let Ok(parsed) = v.trim().parse::<u32>() {
                self.agents.malformed_tool_call_rounds = parsed;
            }
        }
        // Periodic progress-flush nudges for long-running turns.
        if let Ok(v) = std::env::var("KCODE_FLUSH_ENABLED")
            && let Some(parsed) = parse_env_bool(&v)
        {
            self.progress.enabled = parsed;
        }
        if let Ok(v) = std::env::var("KCODE_FLUSH_INTERVAL_SECONDS") {
            if let Ok(parsed) = v.trim().parse::<u64>() {
                self.progress.flush_interval_seconds = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_FLUSH_EVERY_TURNS") {
            if let Ok(parsed) = v.trim().parse::<u32>() {
                self.progress.flush_every_turns = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_FLUSH_TOKEN_THRESHOLD") {
            if let Ok(parsed) = v.trim().parse::<u64>() {
                self.progress.flush_token_threshold = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_PROGRESS_FILE") {
            // An explicitly empty value restores the config-file default rather
            // than pointing the nudge at a nameless path.
            let trimmed = v.trim();
            self.progress.progress_file = if trimmed.is_empty() {
                ProgressConfig::default().progress_file
            } else {
                trimmed.to_string()
            };
        }
        if let Ok(v) = std::env::var("KCODE_PLAN_FILE") {
            // Symmetric with KCODE_PROGRESS_FILE: empty restores the default.
            let trimmed = v.trim();
            self.progress.plan_file = if trimmed.is_empty() {
                ProgressConfig::default().plan_file
            } else {
                trimmed.to_string()
            };
        }
        if let Ok(v) = std::env::var("KCODE_STATE_FILE") {
            // Symmetric with KCODE_PROGRESS_FILE: empty restores the default.
            let trimmed = v.trim();
            self.progress.state_file = if trimmed.is_empty() {
                ProgressConfig::default().state_file
            } else {
                trimmed.to_string()
            };
        }
        // Deterministic context compression (fork of context-prune).
        if let Ok(v) = std::env::var("KCODE_PRUNE_ENABLED")
            && let Some(parsed) = parse_env_bool(&v)
        {
            self.context_prune.enabled = parsed;
        }
        if let Ok(v) = std::env::var("KCODE_PRUNE_MIN_BYTES") {
            if let Ok(parsed) = v.trim().parse::<usize>() {
                self.context_prune.min_bytes = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_PRUNE_REPEATED_THRESHOLD") {
            if let Ok(parsed) = v.trim().parse::<usize>() {
                self.context_prune.repeated_threshold = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_PRUNE_SKELETON")
            && let Some(parsed) = parse_env_bool(&v)
        {
            self.context_prune.skeleton = parsed;
        }
        if let Ok(v) = std::env::var("KCODE_PRUNE_CACHE_PATH") {
            // Empty restores the config-file default rather than pointing the
            // raw-payload cache at a nameless path.
            let trimmed = v.trim();
            self.context_prune.cache_path = if trimmed.is_empty() {
                ContextPruneConfig::default().cache_path
            } else {
                trimmed.to_string()
            };
        }
        // Harness-side parallel execution of independent read-only tool calls.
        if let Ok(v) = std::env::var("KCODE_PARALLEL_TOOLS_ENABLED")
            && let Some(parsed) = parse_env_bool(&v)
        {
            self.parallel_tools.enabled = parsed;
        }
        if let Ok(v) = std::env::var("KCODE_PARALLEL_TOOLS_MAX_CONCURRENCY") {
            if let Ok(parsed) = v.trim().parse::<usize>() {
                self.parallel_tools.max_concurrency = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_PARALLEL_TOOLS_READ_ONLY_TOOLS") {
            // An explicitly empty value restores the default (nothing
            // parallelized) rather than leaving a stale allow-list in place.
            let entries = v
                .split([',', ' ', '\n', '\t', '\r'])
                .map(str::trim)
                .filter(|entry| !entry.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>();
            self.parallel_tools.read_only_tools = if entries.is_empty() {
                ParallelToolsConfig::default().read_only_tools
            } else {
                entries
            };
        }
        // Built-in metadata file-search index (`search_index` tool).
        if let Ok(v) = std::env::var("KCODE_SEARCH_ENABLED")
            && let Some(parsed) = parse_env_bool(&v)
        {
            self.search_index.enabled = parsed;
        }
        if let Ok(v) = std::env::var("KCODE_SEARCH_INDEX_PATH") {
            // Empty restores the config default rather than pointing the index
            // at a nameless path.
            let trimmed = v.trim();
            self.search_index.index_path = if trimmed.is_empty() {
                SearchIndexConfig::default().index_path
            } else {
                trimmed.to_string()
            };
        }
        if let Ok(v) = std::env::var("KCODE_SEARCH_REFRESH") {
            // An unrecognized mode is ignored, not trusted: a typo must degrade
            // to the config default rather than silently disabling refresh.
            let trimmed = v.trim();
            if SearchIndexConfig::is_known_refresh(trimmed) {
                self.search_index.refresh = trimmed.to_string();
            }
        }
        if let Ok(v) = std::env::var("KCODE_SEARCH_MAX_RESULTS") {
            if let Ok(parsed) = v.trim().parse::<usize>() {
                self.search_index.max_results = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_MEMORY_JEV_PROVIDER") {
            self.agents.memory_jev_provider = v.trim().to_ascii_lowercase();
        }
        for (key, target) in [
            ("KCODE_MEMORY_JEV_MODEL", &mut self.agents.memory_jev_model),
            (
                "KCODE_BROWSER_JEV_MODEL",
                &mut self.agents.browser_jev_model,
            ),
            ("KCODE_VOICE_JEV_MODEL", &mut self.agents.voice_jev_model),
        ] {
            if let Ok(value) = std::env::var(key) {
                let value = value.trim();
                *target = (!value.is_empty()).then(|| value.to_string());
            }
        }
        if let Ok(v) = std::env::var("KCODE_MEMORY_MODEL") {
            let trimmed = v.trim();
            self.agents.memory_model = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };
        }
        if let Ok(v) = std::env::var("KCODE_MEMORY_SIDECAR_ENABLED") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.agents.memory_sidecar_enabled = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_MEMORY_EMBEDDING_BACKEND") {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                self.agents.memory_embedding_backend = trimmed.to_string();
            }
        }
        if let Ok(v) = std::env::var("KCODE_MEMORY_EMBEDDING_MODEL") {
            let trimmed = v.trim();
            self.agents.memory_embedding_model = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };
        }
        if let Ok(v) = std::env::var("KCODE_MEMORY_EMBEDDING_BASE_URL") {
            let trimmed = v.trim();
            self.agents.memory_embedding_base_url = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };
        }
        if let Ok(v) = std::env::var("KCODE_MEMORY_EMBEDDING_DIM") {
            if let Ok(parsed) = v.trim().parse::<usize>() {
                self.agents.memory_embedding_dim = Some(parsed);
            }
        }

        // Terminal spawning
        if let Ok(v) = std::env::var("KCODE_SPAWN_HOOK") {
            let trimmed = v.trim();
            // An explicitly empty env value disables a config-file hook.
            self.terminal.spawn_hook = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };
        }
        if let Ok(v) = std::env::var("KCODE_FOCUS_HOOK") {
            let trimmed = v.trim();
            // An explicitly empty env value disables a config-file hook.
            self.terminal.focus_hook = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };
        }

        // Lifecycle hooks. Empty env values disable config-file hooks.
        fn hook_env_override(slot: &mut Option<HookCommands>, key: &str) {
            if let Ok(v) = std::env::var(key) {
                let trimmed = v.trim();
                *slot = if trimmed.is_empty() {
                    None
                } else if trimmed.starts_with('[') {
                    #[derive(serde::Deserialize)]
                    struct HookOverride {
                        commands: HookCommands,
                    }

                    toml::from_str::<HookOverride>(&format!("commands = {trimmed}"))
                        .map(|parsed| parsed.commands)
                        .ok()
                        .or_else(|| Some(HookCommands::one(trimmed)))
                } else {
                    Some(HookCommands::one(trimmed))
                };
            }
        }
        hook_env_override(&mut self.hooks.turn_start, "KCODE_HOOK_TURN_START");
        hook_env_override(&mut self.hooks.turn_end, "KCODE_HOOK_TURN_END");
        hook_env_override(&mut self.hooks.session_start, "KCODE_HOOK_SESSION_START");
        hook_env_override(&mut self.hooks.session_end, "KCODE_HOOK_SESSION_END");
        hook_env_override(&mut self.hooks.pre_tool, "KCODE_HOOK_PRE_TOOL");
        hook_env_override(
            &mut self.hooks.pre_tool_transform,
            "KCODE_HOOK_PRE_TOOL_TRANSFORM",
        );
        if let Ok(v) = std::env::var("KCODE_HOOK_PRE_TOOL_TRANSFORM_TIMEOUT_MS")
            && let Ok(parsed) = v.trim().parse::<u64>()
        {
            self.hooks.pre_tool_transform_timeout_ms = parsed;
        }
        hook_env_override(&mut self.hooks.post_tool, "KCODE_HOOK_POST_TOOL");
        hook_env_override(
            &mut self.hooks.post_tool_feedback,
            "KCODE_HOOK_POST_TOOL_FEEDBACK",
        );
        if let Ok(v) = std::env::var("KCODE_HOOK_POST_TOOL_FEEDBACK_TIMEOUT_MS")
            && let Ok(parsed) = v.trim().parse::<u64>()
        {
            self.hooks.post_tool_feedback_timeout_ms = parsed;
        }
        if let Ok(v) = std::env::var("KCODE_HOOK_PRE_TOOL_TIMEOUT_MS") {
            if let Ok(parsed) = v.trim().parse::<u64>() {
                self.hooks.pre_tool_timeout_ms = parsed;
            }
        }

        // Web search
        if let Ok(v) = std::env::var("KCODE_WEBSEARCH_ENGINE")
            && let Some(engine) = WebSearchEngine::parse(&v)
        {
            self.websearch.engine = engine;
        }
        if let Ok(v) = std::env::var("KCODE_WEBSEARCH_FALLBACK_ENGINES") {
            let engines = parse_env_list(&v)
                .into_iter()
                .filter_map(|item| WebSearchEngine::parse(&item))
                .collect::<Vec<_>>();
            if !engines.is_empty() {
                self.websearch.fallback_engines = engines;
            }
        }
        if let Ok(v) = std::env::var("KCODE_BING_API_KEY")
            && !v.trim().is_empty()
        {
            self.websearch.bing_api_key = Some(v);
        }
        if let Ok(v) = std::env::var("KCODE_BING_API_KEY_ENV")
            && !v.trim().is_empty()
        {
            self.websearch.bing_api_key_env = v;
        }
        if let Ok(v) = std::env::var("KCODE_BING_MARKET")
            && !v.trim().is_empty()
        {
            self.websearch.bing_market = v;
        }
        if let Ok(v) = std::env::var("KCODE_SEARXNG_URL")
            && !v.trim().is_empty()
        {
            self.websearch.searxng_url = Some(v);
        }
        if let Ok(v) = std::env::var("KCODE_WEBSEARCH_PREFER_NATIVE")
            && let Some(parsed) = parse_env_bool(&v)
        {
            self.websearch.prefer_native = parsed;
        }
        if let Ok(v) = std::env::var("KCODE_WEBSEARCH_NATIVE_MAX_USES")
            && let Ok(parsed) = v.trim().parse::<u32>()
        {
            self.websearch.native_max_uses = (parsed > 0).then_some(parsed);
        }
        if let Ok(v) = std::env::var("KCODE_WEBSEARCH_NATIVE_ALLOWED_DOMAINS") {
            self.websearch.native_allowed_domains = parse_env_list(&v);
        }
        if let Ok(v) = std::env::var("KCODE_WEBSEARCH_NATIVE_BLOCKED_DOMAINS") {
            self.websearch.native_blocked_domains = parse_env_list(&v);
        }

        if let Ok(v) = std::env::var("KCODE_TRUSTED_EXTERNAL_AUTH_SOURCES") {
            let mut source_ids = Vec::new();
            let mut source_paths = Vec::new();
            for value in parse_env_list(&v) {
                let trimmed = value.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if trimmed.contains('|') {
                    source_paths.push(trimmed.to_ascii_lowercase());
                } else {
                    source_ids.push(trimmed.to_ascii_lowercase());
                }
            }
            self.auth.trusted_external_sources = source_ids;
            self.auth.trusted_external_source_paths = source_paths;
        }

        // Autoreview
        if let Ok(v) = std::env::var("KCODE_AUTOREVIEW_ENABLED") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.autoreview.enabled = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_AUTOREVIEW_MODEL") {
            let trimmed = v.trim();
            self.autoreview.model = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };
        }

        // Autojudge
        if let Ok(v) = std::env::var("KCODE_AUTOJUDGE_ENABLED") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.autojudge.enabled = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_AUTOJUDGE_MODEL") {
            let trimmed = v.trim();
            self.autojudge.model = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };
        }

        // Ambient
        if let Ok(v) = std::env::var("KCODE_AMBIENT_ENABLED") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.ambient.enabled = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_AMBIENT_PROVIDER") {
            self.ambient.provider = Some(v);
        }
        if let Ok(v) = std::env::var("KCODE_AMBIENT_MODEL") {
            self.ambient.model = Some(v);
        }
        if let Ok(v) = std::env::var("KCODE_AMBIENT_MIN_INTERVAL") {
            if let Ok(parsed) = v.trim().parse::<u32>() {
                self.ambient.min_interval_minutes = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_AMBIENT_MAX_INTERVAL") {
            if let Ok(parsed) = v.trim().parse::<u32>() {
                self.ambient.max_interval_minutes = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_AMBIENT_PROACTIVE") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.ambient.proactive_work = parsed;
            }
        }

        // Safety / notifications
        if let Ok(v) = std::env::var("KCODE_NTFY_TOPIC") {
            self.safety.ntfy_topic = Some(v);
        }
        if let Ok(v) = std::env::var("KCODE_NTFY_SERVER") {
            self.safety.ntfy_server = v;
        }
        if let Ok(v) = std::env::var("KCODE_SMTP_PASSWORD") {
            self.safety.email_password = Some(v);
        }
        if let Ok(v) = std::env::var("KCODE_EMAIL_TO") {
            self.safety.email_to = Some(v);
            self.safety.email_enabled = true;
        }
        if let Ok(v) = std::env::var("KCODE_IMAP_HOST") {
            self.safety.email_imap_host = Some(v);
        }
        if let Ok(v) = std::env::var("KCODE_EMAIL_REPLY_ENABLED") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.safety.email_reply_enabled = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_TELEGRAM_BOT_TOKEN") {
            self.safety.telegram_bot_token = Some(v);
            self.safety.telegram_enabled = true;
        }
        if let Ok(v) = std::env::var("KCODE_TELEGRAM_CHAT_ID") {
            self.safety.telegram_chat_id = Some(v);
        }
        if let Ok(v) = std::env::var("KCODE_TELEGRAM_REPLY_ENABLED") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.safety.telegram_reply_enabled = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_DISCORD_BOT_TOKEN") {
            self.safety.discord_bot_token = Some(v);
            self.safety.discord_enabled = true;
        }
        if let Ok(v) = std::env::var("KCODE_DISCORD_CHANNEL_ID") {
            self.safety.discord_channel_id = Some(v);
        }
        if let Ok(v) = std::env::var("KCODE_DISCORD_BOT_USER_ID") {
            self.safety.discord_bot_user_id = Some(v);
        }
        if let Ok(v) = std::env::var("KCODE_DISCORD_REPLY_ENABLED") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.safety.discord_reply_enabled = parsed;
            }
        }
        // Jade cloud relay channel
        if let Ok(v) = std::env::var("KCODE_JADE_RELAY_API_BASE") {
            self.safety.jade_relay_api_base = Some(v);
        }
        if let Ok(v) = std::env::var("KCODE_JADE_RELAY_TOKEN") {
            self.safety.jade_relay_token = Some(v);
            self.safety.jade_relay_enabled = true;
        }
        if let Ok(v) = std::env::var("KCODE_JADE_RELAY_TOKEN_ID") {
            self.safety.jade_relay_token_id = Some(v);
        }
        if let Ok(v) = std::env::var("KCODE_JADE_RELAY_USER_ID") {
            self.safety.jade_relay_user_id = Some(v);
        }
        if let Ok(v) = std::env::var("KCODE_JADE_RELAY_SESSION_ID") {
            self.safety.jade_relay_session_id = Some(v);
        }
        if let Ok(v) = std::env::var("KCODE_JADE_RELAY_ENABLED") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.safety.jade_relay_enabled = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_JADE_RELAY_REPLY_ENABLED") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.safety.jade_relay_reply_enabled = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_JADE_RELAY_LAUNCH_ENABLED") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.safety.jade_relay_launch_enabled = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_JADE_RELAY_LAUNCH_WORKING_DIR") {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                self.safety.jade_relay_launch_working_dir = Some(trimmed.to_string());
            }
        }
        if let Ok(v) = std::env::var("KCODE_AMBIENT_VISIBLE") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.ambient.visible = parsed;
            }
        }

        // Gateway (iOS/web)
        if let Ok(v) = std::env::var("KCODE_GATEWAY_ENABLED") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.gateway.enabled = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_GATEWAY_PORT") {
            if let Ok(parsed) = v.trim().parse::<u16>() {
                self.gateway.port = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_GATEWAY_BIND_ADDR") {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                self.gateway.bind_addr = trimmed.to_string();
            }
        }

        if let Ok(v) = std::env::var("KCODE_HIBERNATION_IDLE_SECS") {
            if let Ok(seconds) = v.trim().parse::<u64>() {
                self.session.hibernation_idle_secs = seconds;
            }
        }
        if let Ok(v) = std::env::var("KCODE_HIBERNATION_MODE") {
            if let Some(mode) = kcode_config_types::HibernationMode::parse(&v) {
                self.session.hibernation_mode = mode;
            }
        }

        // Power management
        if let Ok(v) = std::env::var("KCODE_PREVENT_SLEEP_WHILE_STREAMING") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.power.prevent_sleep_while_streaming = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_BLOCK_LID_CLOSE") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.power.block_lid_close = parsed;
            }
        }

        // Provider
        if let Ok(v) = std::env::var("KCODE_MODEL") {
            self.provider.default_model = Some(v);
        }
        if let Ok(v) = std::env::var("KCODE_PROVIDER") {
            let trimmed = v.trim().to_lowercase();
            if !trimmed.is_empty() {
                self.provider.default_provider = Some(trimmed);
            }
        }
        if let Ok(v) = std::env::var("KCODE_OPENAI_REASONING_EFFORT") {
            let trimmed = v.trim().to_string();
            if !trimmed.is_empty() {
                self.provider.openai_reasoning_effort = Some(trimmed);
            }
        }
        if let Ok(v) = std::env::var("KCODE_ANTHROPIC_REASONING_EFFORT") {
            let trimmed = v.trim().to_string();
            if !trimmed.is_empty() {
                self.provider.anthropic_reasoning_effort = Some(trimmed);
            }
        }
        if let Ok(v) = std::env::var("KCODE_OPENAI_TRANSPORT") {
            let trimmed = v.trim().to_string();
            if !trimmed.is_empty() {
                self.provider.openai_transport = Some(trimmed);
            }
        }
        if let Ok(v) = std::env::var("KCODE_OPENAI_SERVICE_TIER") {
            let trimmed = v.trim().to_string();
            if !trimmed.is_empty() {
                self.provider.openai_service_tier = Some(trimmed);
            }
        }
        if let Ok(v) = std::env::var("KCODE_OPENAI_NATIVE_COMPACTION_MODE") {
            let trimmed = v.trim().to_ascii_lowercase();
            if !trimmed.is_empty() {
                self.provider.openai_native_compaction_mode = trimmed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_OPENAI_NATIVE_COMPACTION_THRESHOLD_TOKENS") {
            if let Ok(parsed) = v.trim().parse::<usize>() {
                if parsed > 0 {
                    self.provider.openai_native_compaction_threshold_tokens = parsed;
                }
            }
        }
        if let Ok(v) = std::env::var("KCODE_PRESERVE_REASONING_CONTEXT") {
            if let Some(parsed) = parse_env_bool(&v) {
                self.provider.preserve_reasoning_context = parsed;
            }
        }
        if let Ok(v) = std::env::var("KCODE_CROSS_PROVIDER_FAILOVER") {
            if let Some(mode) = CrossProviderFailoverMode::parse(&v) {
                self.provider.cross_provider_failover = mode;
            }
        }
        if let Ok(v) = std::env::var("KCODE_SAME_PROVIDER_ACCOUNT_FAILOVER") {
            if let Some(enabled) = parse_env_bool(&v) {
                self.provider.same_provider_account_failover = enabled;
            }
        }
        if let Ok(v) = std::env::var("KCODE_STREAM_IDLE_TIMEOUT_SECS") {
            if let Ok(parsed) = v.trim().parse::<u64>() {
                if parsed > 0 {
                    self.provider.stream_idle_timeout_secs = parsed;
                }
            }
        }
        if let Ok(v) = std::env::var("KCODE_MAX_RETRIES")
            && let Ok(parsed) = v.trim().parse::<u32>()
            && parsed > 0
        {
            self.provider.max_retries = parsed;
        }
        if let Ok(v) = std::env::var("KCODE_RETRY_BACKOFF_CAP_SECS")
            && let Ok(parsed) = v.trim().parse::<u64>()
            && parsed > 0
        {
            self.provider.retry_backoff_cap_secs = parsed;
        }
        if let Ok(v) = std::env::var("KCODE_REQUEST_COMPRESSION")
            && !v.trim().is_empty()
        {
            self.provider.request_compression = v.trim().to_ascii_lowercase();
        }

        // Copilot premium mode: env var overrides config
        // If set in config but not in env, propagate config -> env
        if let Ok(v) = std::env::var("KCODE_COPILOT_PREMIUM") {
            self.provider.copilot_premium = Some(v);
        } else if let Some(ref mode) = self.provider.copilot_premium {
            let env_val = match mode.as_str() {
                "zero" | "0" => "0",
                "one" | "1" => "1",
                _ => "",
            };
            if !env_val.is_empty() {
                crate::env::set_var("KCODE_COPILOT_PREMIUM", env_val);
            }
        }

        // Explicit environment overrides win, but never export config values:
        // self-written env would mask subsequent config edits/removals.
        if let Ok(v) = std::env::var("KCODE_GEMINI_FORCE_OAUTH") {
            self.provider.gemini_force_oauth = parse_env_bool(&v).unwrap_or(false);
        }

        if let Ok(v) = std::env::var("GOOGLE_CLOUD_PROJECT")
            .or_else(|_| std::env::var("GOOGLE_CLOUD_PROJECT_ID"))
        {
            let v = v.trim();
            if !v.is_empty() {
                self.provider.gemini_project = Some(v.to_string());
            }
        }
    }
}

fn parse_env_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

fn parse_env_list(raw: &str) -> Vec<String> {
    raw.split([',', '\n'])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(ToString::to_string)
        .collect()
}

#[cfg(test)]
mod scratch_state_root_tests {
    use super::*;
    use std::path::{Path, PathBuf};

    const ALL_ENVS: [&str; 6] = [
        kcode_config_types::STATE_DIR_ENV,
        "KCODE_PROGRESS_FILE",
        "KCODE_PLAN_FILE",
        "KCODE_STATE_FILE",
        "KCODE_PRUNE_CACHE_PATH",
        "KCODE_SEARCH_INDEX_PATH",
    ];

    /// Restores the environment and working directory on drop, including when
    /// an assertion panics, so one test cannot leak an override into another.
    struct EnvScope {
        cwd: Option<PathBuf>,
        saved: Vec<(&'static str, Option<std::ffi::OsString>)>,
    }

    impl EnvScope {
        fn new() -> Self {
            let saved = ALL_ENVS
                .iter()
                .map(|key| (*key, std::env::var_os(key)))
                .collect();
            for key in ALL_ENVS {
                crate::env::remove_var(key);
            }
            Self {
                cwd: std::env::current_dir().ok(),
                saved,
            }
        }
    }

    impl Drop for EnvScope {
        fn drop(&mut self) {
            for (key, value) in &self.saved {
                match value {
                    Some(value) => crate::env::set_var(key, value),
                    None => crate::env::remove_var(key),
                }
            }
            if let Some(cwd) = &self.cwd {
                let _ = std::env::set_current_dir(cwd);
            }
        }
    }

    /// The five resolved default paths, in a fixed order.
    fn five_defaults(config: &Config) -> [(&'static str, &str); 5] {
        [
            ("progress_file", &config.progress.progress_file),
            ("plan_file", &config.progress.plan_file),
            ("state_file", &config.progress.state_file),
            ("context_prune.cache_path", &config.context_prune.cache_path),
            ("search_index.index_path", &config.search_index.index_path),
        ]
    }

    #[test]
    fn state_root_from_env() {
        let _lock = crate::storage::lock_test_env();
        let _scope = EnvScope::new();
        let root = tempfile::tempdir().expect("state-root tempdir");
        crate::env::set_var(kcode_config_types::STATE_DIR_ENV, root.path());

        let config = Config::default();
        for (name, path) in five_defaults(&config) {
            let resolved = Path::new(path);
            assert!(
                resolved.is_absolute(),
                "{name} must resolve to an absolute path, got {path:?}"
            );
            assert!(
                resolved.starts_with(root.path()),
                "{name} must live under KCODE_STATE_DIR {} but was {path:?}",
                root.path().display()
            );
        }
    }

    #[test]
    fn state_root_per_repo() {
        let _lock = crate::storage::lock_test_env();
        let _scope = EnvScope::new();
        let repo_a = tempfile::tempdir().expect("repo a");
        let repo_b = tempfile::tempdir().expect("repo b");

        std::env::set_current_dir(repo_a.path()).expect("chdir repo a");
        let first = ProgressConfig::default().progress_file;
        let second = ProgressConfig::default().progress_file;
        assert_eq!(
            first, second,
            "the same working directory must resolve to the same scratch root"
        );

        std::env::set_current_dir(repo_b.path()).expect("chdir repo b");
        let other = ProgressConfig::default().progress_file;
        assert_ne!(
            first, other,
            "two different working directories must not share a scratch root"
        );

        #[cfg(unix)]
        {
            let home = std::env::var_os("HOME").expect("HOME is set on unix test hosts");
            let expected_root = PathBuf::from(home).join(".local").join("state").join("kcode");
            for path in [&first, &other] {
                assert!(
                    Path::new(path).starts_with(&expected_root),
                    "{path:?} must be under {}",
                    expected_root.display()
                );
            }
            assert_ne!(
                Path::new(&first).parent(),
                Path::new(&other).parent(),
                "each repo hash must own a distinct directory"
            );
        }
    }

    #[test]
    fn env_overrides_still_win() {
        let _lock = crate::storage::lock_test_env();
        let _scope = EnvScope::new();
        let root = tempfile::tempdir().expect("state-root tempdir");
        crate::env::set_var(kcode_config_types::STATE_DIR_ENV, root.path());

        let custom = tempfile::tempdir().expect("override tempdir");
        let overrides: [(&str, PathBuf); 5] = [
            ("KCODE_PROGRESS_FILE", custom.path().join("custom-progress.md")),
            ("KCODE_PLAN_FILE", custom.path().join("custom-plan.md")),
            ("KCODE_STATE_FILE", custom.path().join("custom-state.json")),
            ("KCODE_PRUNE_CACHE_PATH", custom.path().join("custom-cache.db")),
            ("KCODE_SEARCH_INDEX_PATH", custom.path().join("custom-index.db")),
        ];
        for (key, value) in &overrides {
            crate::env::set_var(*key, value);
        }

        let mut config = Config::default();
        config.apply_env_overrides();

        assert_eq!(
            config.progress.progress_file,
            overrides[0].1.to_string_lossy()
        );
        assert_eq!(config.progress.plan_file, overrides[1].1.to_string_lossy());
        assert_eq!(
            config.progress.state_file,
            overrides[2].1.to_string_lossy()
        );
        assert_eq!(
            config.context_prune.cache_path,
            overrides[3].1.to_string_lossy()
        );
        assert_eq!(
            config.search_index.index_path,
            overrides[4].1.to_string_lossy()
        );

        // Sanity: the override really differs from the resolved default, so the
        // assertion above proves precedence and not an accidental match.
        let default = Config::default();
        for (key, value) in &overrides {
            assert!(
                !five_defaults(&default)
                    .iter()
                    .any(|(_, path)| Path::new(path) == value.as_path()),
                "{key} override must not equal the resolved default"
            );
        }
    }

    #[test]
    fn no_cwd_relative_default() {
        let _lock = crate::storage::lock_test_env();
        let _scope = EnvScope::new();
        let cwd = tempfile::tempdir().expect("cwd tempdir");
        std::env::set_current_dir(cwd.path()).expect("chdir tempdir");

        let config = Config::default();
        for (name, path) in five_defaults(&config) {
            let resolved = Path::new(path);
            assert!(
                resolved.is_absolute(),
                "{name} must never default to a relative path, got {path:?}"
            );
            assert!(
                !path.starts_with(".kcode/"),
                "{name} must not default to a working-tree .kcode path, got {path:?}"
            );
            assert!(
                !path.contains("/.kcode/") && !path.ends_with("/.kcode"),
                "{name} must not point into a working-tree .kcode dir, got {path:?}"
            );
        }
    }
}
