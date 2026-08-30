use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(name = "git-warden", version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Initialize git-warden in the current repository
    Init,
    /// Install git-warden hooks into the repository
    Install,
    /// Reset git-warden to its default state
    Reset,
    /// Enable git-warden
    Enable,
    /// Disable git-warden
    Disable,
    /// Manage tasks
    Task {
        #[command(subcommand)]
        command: TaskCommand,
    },
    /// Manage hooks
    Hook {
        #[command(subcommand)]
        command: HookCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum TaskCommand {
    /// Create a new task
    Create(TaskCreateArgs),
    /// Enable an existing task
    Enable(TaskNameArgs),
    /// Disable an existing task
    Disable(TaskNameArgs),
    /// Remove an existing task
    Remove(TaskNameArgs),
}

#[derive(Debug, Args)]
pub struct TaskCreateArgs {
    /// Git hook to attach the task to
    #[arg(long)]
    pub hook: HookName,
    /// Name of the task
    #[arg(long)]
    pub name: String,
    /// Language the task is implemented in
    #[arg(long)]
    pub language: Language,
}

#[derive(Debug, Args)]
pub struct TaskNameArgs {
    /// Name of the task
    #[arg(long)]
    pub name: String,
}

#[derive(Debug, Subcommand)]
pub enum HookCommand {
    /// Enable git hooks
    Enable,
    /// Disable git hooks
    Disable,
    /// Reset git hooks to their default state
    Reset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum HookName {
    PreCommit,
    PrePush,
    CommitMsg,
    PostCommit,
    PostCheckout,
    PostMerge,
    PreRebase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Language {
    Python,
    Ruby,
    Lua,
    Shell,
    Node,
}
