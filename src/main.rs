use std::io;
//use rand::Rng;
use std::thread;
use std::time::Duration;
mod chisto;
mod rocketstart;

fn main() {
    let planet_spisok = [
        "Mercury",
        "Venus",
        "Earth",
        "Mars",
        "Jupiter",
        "Saturn",
        "Uranus",
        "Neptune",
        "Moon",
        "Pluto",
    ];

    let  rocket_spisok = [
        "Flamingo",
        "Neptun",
        "Electron",
    ];
    let  location_spisok =[
        "1 - Baikonur Cosmodrome – Baikonur, Kazakhstan",
        "2 - Kennedy Space Center – Florida, United States",
        "3 - Vandenberg Space Force Base – California, United States",
        "4 - Rocket Lab Launch Complex 1 – Mahia Peninsula, New Zealand",
        "5 - Guiana Space Centre (Centre Spatial Guyanais) \
            – Kourou, French Guiana (France)"];

    println!("Hello, this is viskub kosmo game");
    println!("Commands:");
    println!("Start  engineer = 1");
    println!("Start wikipedia = 2");
    println!("Stop  = 0");

    let mut command = String::new();
    io::stdin()
        .read_line(&mut command)
        .expect("Failed to read line");

    let command = command.trim(); // КЛЮЧОВЕ

    if command == "0" {
        println!("Game stopped");
        return;
    }

    if command == "1" {
        println!("Game started");
        println!(
            "Today you will become the leader of a space mission.
You will be able to choose who to launch,
where and on what."
        );
        thread::sleep(Duration::from_secs(5));
        chisto::clear_console();


        println!("Available planets:");
        for planet in planet_spisok {
            thread::sleep(Duration::from_millis(500));
            println!("- {}", planet);
        }
        let mut planet = String::new();
        println!("Choose planet: ");
        io::stdin().read_line(&mut planet).expect("Failed to read line");
        let planet = planet.trim().to_lowercase();
        println!("\x1b[32moh {} a great choice\x1b[0m", planet);
        chisto::clear_console();
        println!("But you have to get to this planet somehow.");


        thread::sleep(Duration::from_secs(5));
        chisto::clear_console();
        println!("Available rockets:");
        for rocket in rocket_spisok {
            thread::sleep(Duration::from_millis(500));
            println!("- {}", rocket);
        }
        let mut rocket = String::new();
        println!("Choose rocket: ");
        io::stdin().read_line(&mut rocket).expect("Failed to read line");
        let rocket = rocket.trim().to_lowercase();
        println!("\x1b[94m{}\x1b[0m", rocket);
        println!("\x1b[32moh {} a great choice\x1b[0m", rocket);
        thread::sleep(Duration::from_secs(2));
        chisto::clear_console();

        println!("Available location:");
        for location in &location_spisok {
            thread::sleep(Duration::from_millis(500));
            println!("- {}", location);
        }
        let mut location = String::new();
        println!("Choose planet: ");
        io::stdin().read_line(&mut location).expect("Failed to read line");
        let location = location.trim();
        let location1: u8 = location.parse().expect("Failed to parse location");
        println!("\x1b[32moh {} a great choice\x1b[0m", location1);
        chisto::clear_console();
    }
    if command == "2" {
        println!("Game started");
        //println!("{:?}",&location_spisok);
        for letter in &location_spisok {
            println!("{}",letter);
            thread::sleep(Duration::from_secs(2))
        }
















        //rocketstart::launch(&rocket, &planet, &location1);
}

}
