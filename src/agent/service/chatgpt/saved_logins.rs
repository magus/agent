use security_framework::item::{ItemClass, ItemSearchOptions, Limit};
use security_framework::passwords;
use std::io;

const PREFIX: &str = "com.iamnoah.agent.workspace.";
const SUFFIX: &str = ".chatgpt";
const NOT_FOUND: i32 = -25300;

/// The Keychain name of a workspace's ChatGPT login.
pub(super) fn login_name(workspace_id: &str) -> String {
    format!("{PREFIX}{workspace_id}{SUFFIX}")
}

/// Lists the workspaces with a ChatGPT login in Keychain, without reading the logins.
pub(in crate::service) fn saved_logins() -> io::Result<Vec<String>> {
    let items = match ItemSearchOptions::new()
        .class(ItemClass::generic_password())
        .load_attributes(true)
        .limit(Limit::All)
        .search()
    {
        Ok(items) => items,
        Err(error) if error.code() == NOT_FOUND => return Ok(Vec::new()),
        Err(error) => return Err(io::Error::other(error)),
    };

    Ok(items
        .iter()
        .filter_map(|item| {
            let name = item.simplify_dict()?.remove("svce")?;
            let id = name.strip_prefix(PREFIX)?.strip_suffix(SUFFIX)?;
            Some(id.to_owned())
        })
        .collect())
}

pub(in crate::service) fn remove_login(workspace_id: &str) -> io::Result<()> {
    match passwords::delete_generic_password(&login_name(workspace_id), "account") {
        Err(error) if error.code() != NOT_FOUND => Err(io::Error::other(error)),
        _ => Ok(()),
    }
}

#[cfg(test)]
#[path = "saved_logins_test.rs"]
mod saved_logins_test;
