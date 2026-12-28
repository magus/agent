//! The tools a workspace offers to its chats and its clients.

mod copy_call;
mod mac_call;
mod tool_caller;
mod tool_list;
mod tool_outcome;
#[allow(clippy::module_inception)]
mod workspace_tools;

pub(crate) use tool_caller::ToolCaller;
pub(crate) use tool_list::tool_list;
pub(crate) use tool_outcome::ToolOutcome;
pub(crate) use workspace_tools::WorkspaceTools;

#[cfg(test)]
mod test_workspace;
#[cfg(test)]
mod workspace_tools_test;

#[cfg(test)]
pub(crate) use test_workspace::TestWorkspace;
