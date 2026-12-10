use sha2::{Digest, Sha256};

pub(super) fn default_workspace_name(workspace_id: &str) -> String {
    // Each workspace already has a random UUID. Reuse it so even older workspaces
    // without a stored name get the same suggestion after a service restart.
    let seed = Sha256::digest(workspace_id.as_bytes());
    let adjectives = [
        "Amber", "Bright", "Calm", "Clear", "Cool", "Copper", "Coral", "Crisp", "Distant", "Early",
        "Emerald", "Gentle", "Golden", "Grand", "Green", "Hidden", "High", "Indigo", "Ivory",
        "Jade", "Little", "Misty", "Open", "Quiet", "Rosy", "Shady", "Silver", "Still", "Sunny",
        "Swift", "Warm", "Wild",
    ];
    let nouns = [
        "Arbor", "Arch", "Bank", "Bay", "Beacon", "Birch", "Bluff", "Branch", "Brook", "Canyon",
        "Cape", "Cedar", "Channel", "Cliff", "Cloud", "Coast", "Cove", "Creek", "Crest", "Dawn",
        "Dell", "Dune", "Elm", "Fern", "Field", "Finch", "Forest", "Garden", "Glade", "Glen",
        "Grove", "Harbor", "Haven", "Heath", "Hill", "Hollow", "Horizon", "Inlet", "Island",
        "Isle", "Lake", "Landing", "Leaf", "Ledge", "Maple", "Marsh", "Meadow", "Mesa", "Oak",
        "Orchard", "Path", "Peak", "Pine", "Point", "Pond", "Reed", "Ridge", "River", "Shore",
        "Spring", "Stone", "Stream", "Valley", "Willow",
    ];
    let adjective = adjectives[usize::from(seed[0]) % adjectives.len()];
    let noun = nouns[usize::from(seed[1]) % nouns.len()];
    format!("{adjective} {noun}")
}
