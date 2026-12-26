#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Event-sourced pure-Rust agent loop, CAS checkpoints, hash-anchored edits, and taint lanes.

pub mod cas;
pub mod codemode;
pub mod contract;
pub mod edit;
pub mod forges;
pub mod goal;
pub mod ipc;
pub mod loop_exec;
pub mod orchestrator;
pub mod prompt;
pub mod providers;
pub mod runtime;
pub mod trackers;
pub mod types;
pub mod usage;

pub use cas::{
    CheckpointLedger, DEFAULT_MAX_CAS_BLOBS, DEFAULT_MAX_CAS_BYTES, FileTurnCheckpoint,
    MAX_CHECKPOINT_ENTRIES, MemoryCasStore, sha256_blob,
};
pub use codemode::{
    AgentCodemodeClient, DEFAULT_PTC_OUTPUT_BYTES, MAX_PTC_RPC_PAYLOAD_BYTES, PtcDispatcher,
    ToolOutputEnvelope, build_ptc_output_envelope, ptc_local_grammar_constraint,
};
pub use contract::{ContractError, SrxContract, TOOL_ENVELOPE_DELIM, split_tool_envelope};
pub use edit::{
    EditFallbackMode, FreshAnchor, HashAnchorOutcome, HashAnchoredEdit, apply_hash_anchored_edit,
    compute_line_anchor, fresh_anchors,
};
pub use forges::{
    AzureDevOpsForgeClient, BitbucketForgeClient, ForgeHttpMethod, ForgeHttpRequest,
    ForgeHttpResponse, ForgeHttpTransport, GitLabForgeClient, GiteaForgeClient, MutationContext,
    StackBranch, StackMergePlan, build_github_project_v2_status_mutation, execute_pinned_request,
    plan_stack_merge_through, validate_outbound_forge_request, verify_mutation_approval,
};
pub use goal::{
    AgentSessionSnapshot, BtwOutcome, CompactionReport, GoalHaltReason, GoalRunOutcome,
    GoalStartRequest, MAX_FILE_HISTORY_DIGESTS, MAX_SNAPSHOT_FILE_BYTES, MAX_TOOL_CALLS_PER_TURN,
    ModeTransitionAuthority, ModeTransitionRecord, READ_ONLY_TOOLS,
    SESSION_SNAPSHOT_SCHEMA_VERSION, SteerHandle, TranscriptEntry, is_context_overflow_error,
};
pub use ipc::{AgentIpcClient, default_worker_sock};
pub use loop_exec::{
    AgentLoopConfig, AgentLoopRunner, AgentRunOutcome, AgentToolCall, AgentTurnEvent,
    BuiltinWorkspaceTools, OsCommandRunner, extract_tool_calls,
};
pub use orchestrator::{
    AskQuestionAnswer, AskQuestionBatch, AskQuestionItem, ForkLineage, ForkTarget,
    LearnArtifactKind, LearnProposal, MAX_ACTIVE_SUBAGENTS, MAX_ASK_OPTIONS,
    MAX_SUBAGENT_INBOX_MESSAGES, MIN_ASK_OPTIONS, PlanExecuteSession, PlanHandoffArtifact,
    PlanPhase, SubagentInstance, SubagentManager, SubagentState, SubagentTypeDef,
    SubagentWorkspaceMode, distill_learn_proposal, fork_session_snapshot, is_tool_allowed_in_phase,
};
pub use prompt::{
    AssembledPrompt, BtwResponse, BtwRunner, CrossAgentDiscovery, DiscoveredProfile,
    InstructionPayload, MAX_INLINE_SKILL_STUBS, MAX_INLINE_SKILL_TOKENS, MAX_ZONE0_TOOLS_TOKENS,
    MINIMAL_HELLO_TAX_TOKENS, PromptAssembler, RuleLoader, ScopedRule, SkillStub, TaintLane,
    TaintTracker, ZONE0_FROZEN_TOOLS, approx_tokens, cached_secret_matcher, zone0_tools_json,
};
pub use providers::{
    AccountSlot, CliReleaseCandidate, CliUpdatePolicy, CliUpdateVerdict,
    DEFAULT_MIN_RELEASE_AGE_SECS, MultiAccountRegistry, evaluate_cli_update,
    parse_provider_quota_headers,
};
pub use runtime::dispatch_intent;
pub use runtime::{
    COUNCIL_COLD_AUDIT_RESERVE_PCT, COUNCIL_LOCAL_MAX_LENSES, COUNCIL_LOCAL_MAX_SEATS,
    COUNCIL_MAX_ROUNDS, CompactionGuard, CouncilConfig, CouncilFirewallOutcome, CouncilRuntime,
    CouncilSeatDraft, ForgeOriginPolicy, GoalLoopGuard, HyperplanOutcome, HyperplanRequest,
    HyperplanRuntime, InboxMessage, LoopThrashGuard, LoopThrashSnapshot, MAX_EDIT_REVERT_CYCLES,
    MAX_FAILURE_DIGEST_SUMMARY_BYTES, MAX_IDENTICAL_ERRORS, MAX_PTC_SYNTAX_STREAK,
    OVERFLOW_RETRY_FACTORS, ObserverInspectionGuard, ObserverInspectionRequest, ReportDraftGuard,
    ReportRoute, ScoutArtifact, SessionInbox, Stage2AuditInput, ToolExecJournal, UnifiedLoopDriver,
    UnifiedLoopSnapshot, UnifiedLoopStepOutcome, V01_GOAL_MAX_ROUNDS, V01_GOAL_MAX_STALLS,
    V02_LOOP_MAX_GENERATIONS, execute_hyperplan_worker, execute_loop_tick_worker,
    execute_work_wave_worker,
};
pub use trackers::{
    JiraIssue, LinearIssue, adf_to_markdown, build_jira_update_payload,
    build_linear_update_mutation, import_tracker_issue_to_plan_markdown, markdown_to_adf,
    parse_jira_issue_json, parse_linear_issues_graphql,
};
pub use types::{
    ALL_ACCOUNT_PROVIDERS, AccountHandle, AccountProfileStore, AccountProvider, AcpClient,
    AcpEvent, AgentError, BlobDigest, BrowserSnapshotRef, ByoExecutionTier, CacheMissReason,
    CacheRetention, CancelToken, CasStore, CommandRunner, CreatedIssue, DefaultPreCompressHook,
    FencedSessionPivot, ForgeKind, ForgeProvider, GrammarConstraint, InboxMode, IssueSummary,
    IssueTrackerProvider, LlmError, LlmRequest, LlmTransport, LlmUsage, LoopbackProxyTransport,
    MapCompleteness, MapNodeSummary, MapProvider, MapQueryRequest, MapQueryResponse, McpBridge,
    McpScopePolicy, ModelIntent, OSC7501_FALLBACK_WINDOW_MS, OnnxProvider, PivotSource,
    PreCompressHook, PreCompressSnapshot, PromptBudget, PullRequestSummary, QuotaTracker,
    QuotaWindow, RedactedSessionId, RepoInspector, RuleApplyMode, StreamChunk, SwarmRoleDescriptor,
    SwarmRoleId, SwarmRoleRegistry, ToolExecRecord, ToolExecState, ToolProvider, ToolResult,
    ToolStub, WireProtocol,
};
pub use usage::{
    MAX_USAGE_FIELD_BYTES, MAX_USAGE_LINE_BYTES, MAX_USAGE_LINES, MAX_USAGE_LOG_BYTES,
    MAX_USAGE_SUMMARY_BYTES, ParsedUsageEvent, UsageParseReport, UsageSourceTool, UsageTotals,
    parse_usage_log_file, parse_usage_log_str,
};
