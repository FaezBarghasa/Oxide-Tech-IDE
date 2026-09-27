pub mod approvals;
pub mod claude_arsenal;
pub mod claude_bridge;
pub mod compiler_guard;
pub mod context_compiler;
pub mod cortex_engine;
pub mod cuda_discovery;
pub mod dag;
pub mod errors;
pub mod forge_engine;
pub mod harness_engine;
pub mod jail;
pub mod local_history;
pub mod local_memory;
pub mod loop_engine;
pub mod plain_text_processor;
pub mod privacy_guard;
pub mod pty_adapter;
pub mod runtime;
pub mod sandbox;
pub mod security_broker;
pub mod skills_engine;
pub mod telemetry;
pub mod worktree_manager;

pub use jail::{normalize_path, WorkspaceJail};
pub use compiler_guard::{CompilerGuard, HealingActionType, HealingSuggestion};
pub use local_history::{LocalHistoryEngine, LocalHistoryRevision};

pub use approvals::{MergeDecision, SwarmCritic, TaskState, Workflow};
pub use claude_arsenal::{
    ClaudeArsenal, OxBashResult, OxEditResult, OxGrepMatch, OxGrepResult, OxReadResult,
};
pub use claude_bridge::{
    ClaudeBridge, ClaudeConvention, ClaudeMcpConfig, ClaudeSlashCommand, McpServerConfig,
};
pub use context_compiler::{SlicedContext, SymbolChunk, TokenixEngine};
pub use cortex_engine::{
    CortexBackend, CortexHal, CortexQueryResult, DeviceCapabilities, EmbeddingChunk,
    MTreeIndexConfig, Qwen3EmbeddingEngine, SurrealMTreeIndex,
};
pub use cuda_discovery::{discover_cuda, CudaDeviceDetails, CudaDiscoveryResult};
pub use dag::{AgentType, SwarmDag, TaskNode, TaskStatus, WaveScheduler};
pub use errors::{OxideError, OxideResult};
pub use forge_engine::{
    ForgeEngine, ForgeSynthesisRequest, ForgeSynthesisResult, ForgedToolSummary,
    ToolExecutionResult, ToolManifest,
};
pub use harness_engine::{HarnessEngine, HarnessEvidence, VerifierType};
pub use local_memory::{
    DeveloperExpertiseProfile, LocalMemoryEngine, MemoryEntry, MemoryKind, MemoryScope,
};
pub use loop_engine::{EorPhase, LoopEngine, ObservationResult, TaskContext};
pub use plain_text_processor::ANSIStreamCleaner;
pub use privacy_guard::{InferenceRequestMetadata, PrivacyGuard};
pub use pty_adapter::PtyTerminalSession;
pub use runtime::build_hyper_runtime;
pub use sandbox::{ExecutionResult, SandboxCleanup, SandboxExecutor};
pub use security_broker::{AskpassBroker, SecretBroker};
pub use skills_engine::{LocalSkill, SkillsEngine};
pub use telemetry::{LogEvent, TelemetryPipeline};
pub use worktree_manager::WorktreeManager;
