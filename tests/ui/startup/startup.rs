use crate::service::{
    desktop_lock::shared_desktop,
    mac::{Home, Mac},
};
use std::fs;
use std::io;

#[test]
fn startup_error() -> io::Result<()> {
    let _desktop = shared_desktop();
    let home = Home::new()?;
    fs::write(
        home.0.join("Library"),
        "Prevent creation of Application Support",
    )?;
    let mac = Mac::launch(home)?;
    mac.check(&["startup_error"])
}
