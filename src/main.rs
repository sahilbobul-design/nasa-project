mod satellite;
mod collison;
mod blockchain;

use satellite::Satellite;
use collison::calculate_distance;
use blockchain::Blockchain;

fn main() {
    println!("Orbitchain simulation");

    let sat1 = Satellite {
        name: String::from("SAT-A"),
        radius: 7000.0,
        angular_velocity: 0.05,
    };

    let sat2 = Satellite {
        name: String::from("DEBRIS-B"),
        radius: 7050.0,
        angular_velocity: 0.051,
    };

    let t = 100.0;
    let (x1, y1) = sat1.position(t);
    let (x2, y2) = sat2.position(t);

    println!("{} position: ({:.2}, {:.2})", sat1.name, x1, y1);
    println!("{} position: ({:.2}, {:.2})", sat2.name, x2, y2);

    let distance = calculate_distance(x1, y1, x2, y2);
    println!("closest distance: {:.2} km", distance);

    let mut chain = Blockchain::new();
    if distance < 150.0 {
        println!("Collision risk detected! Adding event to blockchain...");
        chain.add_block(format!("collision risk detected distance: {:.2} km", distance));
    } else {
        println!("Safe orbit, no collision risk detected.");
    }

    chain.print_chain();
}
