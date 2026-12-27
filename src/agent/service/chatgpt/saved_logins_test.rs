use super::*;

#[test]
fn removing_a_login_leaves_the_others() {
    // Use disposable Keychain entries. Other entries on this Mac are only listed.
    let removed = uuid::Uuid::new_v4().to_string();
    let kept = uuid::Uuid::new_v4().to_string();
    for id in [&removed, &kept] {
        passwords::set_generic_password(&login_name(id), "account", b"fixture").unwrap();
    }

    remove_login(&removed).unwrap();
    // A workspace that never signed in has nothing to remove.
    remove_login(&removed).unwrap();
    let saved = saved_logins().unwrap();

    remove_login(&kept).unwrap();
    assert!(!saved.contains(&removed));
    assert!(saved.contains(&kept));
}
