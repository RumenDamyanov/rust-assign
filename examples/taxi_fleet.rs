use rumenx_assign::{Solver, minimize};

fn main() -> Result<(), rumenx_assign::Error> {
    let taxis = ["car 12", "car 40"];
    let requests = ["station", "hospital", "airport"];
    let eta_minutes = [[4, 8, 6], [9, 3, 7]];

    let assignment = minimize(&eta_minutes, Solver::Hungarian)?;
    assert_eq!(assignment.total(), 7);
    assert_eq!(assignment.pairs(), &[(0, 0), (1, 1)]);
    assert_eq!(assignment.unassigned_cols(), &[2]);

    println!("served with total ETA {} minutes", assignment.total());
    for &(taxi, request) in assignment.pairs() {
        println!(
            "  {} -> {} ({} min)",
            taxis[taxi], requests[request], eta_minutes[taxi][request]
        );
    }
    for &request in assignment.unassigned_cols() {
        println!("  still waiting: {}", requests[request]);
    }
    Ok(())
}
