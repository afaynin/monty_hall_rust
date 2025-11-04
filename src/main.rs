use rand::Rng; 
use std::collections::HashSet;

fn main() {
    // println!("{}",(perform_scenario(None, false)));
    let mut got_goat = 0;
    let total_trys = 100000;
    let stick_with_original_door = false;
    for _ in 0..total_trys {
        if perform_scenario(None, stick_with_original_door) {
            got_goat += 1;
        }
    }
    println!("{}", got_goat);
    println!("{}", got_goat as f32 / total_trys as f32);
}
fn create_scenario(door: usize) -> [usize;3] {
    let mut doors: [usize; 3] = [0, 0, 0];
    doors[door] = 1;
    doors
}
fn perform_scenario(door: Option<usize>, stick_with_original_door: bool) -> bool {
    let mut rng = rand::thread_rng();
    let door = match door {
        Some(d) => d,
        None => rng.gen_range(0..3),
    };
    let goat_door = rng.gen_range(0..3);
    let doors = create_scenario(goat_door);
    let init_choice = rng.gen_range(0..3); 
    let goatdoor_rng= rng.gen_range(1..3); 
    let mut valid_doors = valid_doors(doors, init_choice, goat_door, goatdoor_rng);
    if (stick_with_original_door){
        doors[init_choice] == 1
    }
    else {
        valid_doors.remove(&init_choice);
        let mut other_door = 12;
        if (valid_doors.contains(&0)) {
            other_door = 0;
        }
        if (valid_doors.contains(&1)) {
            other_door = 1;
        }
        if (valid_doors.contains(&2)) {
            other_door = 2;
        }
        doors[other_door] == 1
    }
    


}
fn valid_doors(doors: [usize;3], choice: usize, goat_door: usize, rng: usize) -> HashSet<usize> {
    let mut viable_doors = HashSet::new();
    if (choice == goat_door) {
        viable_doors.insert(choice);
        viable_doors.insert((choice + rng)% 3);
        viable_doors
    }
    else {
        viable_doors.insert(choice);
        viable_doors.insert(goat_door);
        viable_doors
    }
}

