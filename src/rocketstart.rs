use std::thread;
use std::time::Duration;
use std::collections::HashMap;
pub fn launch(rocket: &str, planet: &str, location: &u8) {

    let location_map: HashMap<u8, &str> = [
        (1, "Baikonur Cosmodrome – Baikonur, Kazakhstan"),
        (2, "Kennedy Space Center – Florida, United States"),
        (3, "Vandenberg Space Force Base – California, United States"),
        (4, "Rocket Lab Launch Complex 1 – Mahia Peninsula, New Zealand"),
        (5, "Guiana Space Centre – Kourou, French Guiana (France)"),
    ].into_iter().collect();

    // доступ
    let location_name = location_map.get(&location).unwrap();



    println!("{} is launching on {} from {}", rocket, planet,location_name);
    thread::sleep(Duration::from_secs(1));


}
