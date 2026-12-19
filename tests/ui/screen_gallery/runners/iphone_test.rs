use super::{EstimatedSeconds, iphone::schedule, runner::Scenario, scenario_list};
use std::collections::BTreeSet;

#[test]
fn every_scenario_runs_once_across_nonempty_groups() {
    let cases = scenario_list::selected("iphone").unwrap();
    let registered: BTreeSet<_> = cases.iter().map(|scenario| scenario.name).collect();
    assert_eq!(registered.len(), cases.len());
    assert!(!registered.contains("settings"));

    for count in 1..=cases.len() + 1 {
        let group_list = schedule(cases.clone(), count);
        assert_eq!(group_list.len(), count.min(cases.len()));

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
    let cases = scenario_list::selected("iphone").unwrap();
    let group_list = schedule(cases.clone(), 1);
    for (scheduled, registered) in group_list[0].iter().zip(cases) {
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

    let group_list = schedule(scenario_list.iter().collect(), 2);
    assert_eq!(group_list[0].len(), 1);
    assert_eq!(group_list[0][0].name, "d");
    assert_eq!(group_list[1].len(), 3);
    assert_eq!(group_list[1][0].name, "b");
}

#[test]
fn a_focused_scenario_uses_one_simulator() {
    for scenario in scenario_list::selected("iphone").unwrap() {
        let group_list = schedule(vec![scenario], 2);
        assert_eq!(group_list.len(), 1);
        assert_eq!(group_list[0].len(), 1);
        assert_eq!(group_list[0][0].name, scenario.name);
    }
}
