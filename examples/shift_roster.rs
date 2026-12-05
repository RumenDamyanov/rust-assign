use rumenx_assign::{Solver, maximize};

fn main() -> Result<(), rumenx_assign::Error> {
    let workers = ["Nia", "Omar", "Priya"];
    let shifts = ["morning", "afternoon", "night"];
    // Higher is a stronger preference. The crate maximizes the sum.
    let preference = [[9, 2, 7], [4, 8, 3], [6, 5, 8]];

    let assignment = maximize(&preference, Solver::Hungarian)?;
    assert_eq!(assignment.total(), 25);
    assert_eq!(assignment.pairs(), &[(0, 0), (1, 1), (2, 2)]);

    println!("preference total {}", assignment.total());
    for &(worker, shift) in assignment.pairs() {
        println!(
            "  {} -> {} ({})",
            workers[worker], shifts[shift], preference[worker][shift]
        );
    }
    Ok(())
}
