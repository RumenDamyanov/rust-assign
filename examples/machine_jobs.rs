use rumenx_assign::{Solver, minimize};

fn main() -> Result<(), rumenx_assign::Error> {
    let machines = ["lathe", "press", "welder", "mill"];
    let jobs = ["bracket", "shaft", "plate", "housing"];
    let setup_cost = [
        [82, 83, 69, 92],
        [77, 37, 49, 92],
        [11, 69, 5, 86],
        [8, 9, 98, 23],
    ];

    let assignment = minimize(&setup_cost, Solver::Hungarian)?;
    assert_eq!(assignment.total(), 140);
    assert_eq!(assignment.pairs(), &[(0, 2), (1, 1), (2, 0), (3, 3)]);

    println!("setup total {}", assignment.total());
    for &(machine, job) in assignment.pairs() {
        println!(
            "  {} -> {} ({})",
            machines[machine], jobs[job], setup_cost[machine][job]
        );
    }
    Ok(())
}
