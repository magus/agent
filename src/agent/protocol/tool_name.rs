use serde::Serialize;
use serde_json::Value;

// Keep Serde and string lookups on the same protocol spelling.
macro_rules! tool_names {
    ($($variant:ident => $name:literal),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
        pub(crate) enum ToolName {
            $(#[serde(rename = $name)] $variant),+
        }

        impl ToolName {
            pub(crate) fn from_value(value: &Value) -> Option<Self> {
                match value.as_str()? {
                    $($name => Some(Self::$variant)),+,
                    _ => None,
                }
            }

            pub(crate) fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $name),+
                }
            }
        }
    };
}

tool_names! {
    Search => "search",
    ShowButtons => "show_buttons",
    Copy => "copy",
    ShowDesktopPermissions => "show_desktop_permissions",
    Shell => "shell",
    Computer => "computer",
    State => "state",
    Check => "check",
    Cancel => "cancel",
    Conversations => "conversations",
}
