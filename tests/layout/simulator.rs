use super::simulator::Simulator;

#[test]
fn layout() {
    let simulator = Simulator::new(None);
    let home = simulator.home("com.iamnoah.agent");
    super::mock_service::start(
        &home,
        |_| crate::protocol::ConversationView {
            entry_list: vec![crate::protocol::Entry::text("Agent", "Layout example")],
            ..Default::default()
        },
        |_| Ok(None),
    )
    .unwrap();
    simulator.launch();
    assert!(simulator.check("Layout", None), "iPhone layout test failed");
}
