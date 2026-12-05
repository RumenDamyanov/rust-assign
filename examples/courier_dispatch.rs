use rumenx_assign::{Solver, minimize};

fn main() -> Result<(), rumenx_assign::Error> {
    let couriers = ["bike", "car", "scooter"];
    let orders = ["noodles", "catering", "pharmacy"];
    // None is a pair the dispatch rules forbid. The solver never sees a vehicle type.
    let eta_minutes = [
        [Some(10), None, Some(12)],
        [Some(7), Some(9), Some(8)],
        [Some(15), Some(6), Some(11)],
    ];

    let assignment = minimize(&eta_minutes, Solver::Hungarian)?;
    assert_eq!(assignment.total(), 24);
    assert_eq!(assignment.pairs(), &[(0, 0), (1, 2), (2, 1)]);

    println!("pickup delay {} minutes", assignment.total());
    for &(courier, order) in assignment.pairs() {
        let minutes = eta_minutes[courier][order].expect("chosen pair");
        println!(
            "  {} -> {} ({} min)",
            couriers[courier], orders[order], minutes
        );
    }
    Ok(())
}
