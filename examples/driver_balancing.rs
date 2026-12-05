use rumenx_assign::{Solver, minimize};

fn main() -> Result<(), rumenx_assign::Error> {
    let drivers = ["Ada", "Bo", "Chen"];
    let slots = ["North", "Center", "South"];
    // Seconds from each driver to each open slot. One balancing cycle.
    let eta_seconds = [[8, 4, 7], [5, 9, 6], [6, 3, 5]];

    let optimal = minimize(&eta_seconds, Solver::Hungarian)?;
    let greedy = minimize(&eta_seconds, Solver::Greedy)?;
    assert_eq!(optimal.total(), 14);
    assert_eq!(optimal.pairs(), &[(0, 1), (1, 0), (2, 2)]);
    assert_eq!(greedy.total(), 15);
    assert_eq!(greedy.pairs(), &[(0, 2), (1, 0), (2, 1)]);

    println!("Hungarian {}s, greedy {}s", optimal.total(), greedy.total());
    for &(driver, slot) in optimal.pairs() {
        println!(
            "  {} -> {} ({}s)",
            drivers[driver], slots[slot], eta_seconds[driver][slot]
        );
    }
    Ok(())
}
