use super::{EstimatedSeconds, iphone::schedule, runner::Scenario, scenario_list::ALL};
use std::collections::BTreeSet;

#[test]
fn every_scenario_runs_once_across_nonempty_groups() {
    let registered: BTreeSet<_> = ALL.iter().map(|scenario| scenario.name).collect();
    assert_eq!(registered.len(), ALL.len());

    for count in 1..=ALL.len() + 1 {
        let group_list = schedule(ALL, count);
        assert_eq!(group_list.len(), count.min(ALL.len()));

        let mut remaining = registered.clone();
        for group in group_list {
            assert!(!group.is_empty());
            for scenario in group {
                assert!(remaining.remove(scenario.name), "{}", scenario.name);
            }
        }
        assert!(remaining.is_empty());
    }
}

#[test]
fn a_single_simulator_keeps_registration_order() {
    let group_list = schedule(ALL, 1);
    for (scheduled, registered) in group_list[0].iter().zip(ALL) {
        assert_eq!(scheduled.name, registered.name);
    }
}

#[test]
fn the_longest_scenario_balances_three_shorter_scenarios() {
    let scenario_list = [("a", 2), ("b", 5), ("c", 3), ("d", 10)].map(|(name, iphone)| Scenario {
        name,
        estimated_seconds: EstimatedSeconds { iphone },
        run: |_| unreachable!(),
    });

    let group_list = schedule(&scenario_list, 2);
    assert_eq!(group_list[0].len(), 1);
    assert_eq!(group_list[0][0].name, "d");
    assert_eq!(group_list[1].len(), 3);
    assert_eq!(group_list[1][0].name, "b");
}

#[test]
fn a_focused_scenario_uses_one_simulator() {
    for scenario in ALL {
        let group_list = schedule(std::slice::from_ref(scenario), 2);
        assert_eq!(group_list.len(), 1);
        assert_eq!(group_list[0].len(), 1);
        assert_eq!(group_list[0][0].name, scenario.name);
    }
}
