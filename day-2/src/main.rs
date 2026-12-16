use std::collections::HashMap;

fn main() {
    // let input = "groovyyoyo";
    let input = "yggvgoyggrgovrgvvogyyvvryyggygvgvvogovyovoggrrvvrovgyvyovyooggyvrgvgvrggggvrrvoggvoyogvvgvygyvgvvgyvyrgggrvggovrgvogrvrovgroorgovgggyyvoygrovyroygogogryvvgrvrroyvovyoyvvovyyogyyogvgvogvvgvgyrgvooyryrgovyvygyyrrvvvyoygyoyovyvgoryyrggvyooovgyvyoggvovyyvgororrrygorgyogggvryyryvgoorgvoyryyovgyvygogogvyvrvygrryogryoyggggryrgroorvvgrygovyvyyvgrrygvorgvooygygovrvvyoggvrgryvvvgvvgvgrgrvoygogvvvyvgvrrygvovvyyvgggvvorgoogvgyggyvvrovygyyorgvgvyoyvyvrorgryyvvogygggovggovvvggyoggvvgvgvgvvoovvovryvvvovgovgrvgooyovgoggyogvrgvgrygyyooorgogoovvyovvvoygvygygoygovgoyogvgogygovgvyggvgvgooyrrvgvggrvvgyyyyygrggvovrvgoryooyrggovvgvoogrygygorvrrrgovvyvvvogygyvygrgrgoyrvgvvrygyyogvrrgoyryrvrvyoyggyrgggyvgorvgyoggvoyvrvvorygovvygovvovvogyovvrvyogvyyrogyvvggvvygooyvggvgvvyvgoovvoggvgrvrgoyoyyovyvyoyoyvyggorvogyogyvyyyyyoygvrgggyrvgvgovyrvgogoorovgvvvgvryovgyvyvyoryoyggogorygvyrgooyvvgryyyrvyvvrgvgoorggvvgrvvgovoyvgyogvoggovoovgvgygvrvovyyovogoyvrvvgoyyovgvygvogyvvvgyyvrrrgryoyvogvvgyovovygvgggvyrggrvvvovrrorvvrgovvoorygvvvrggvgrvrgogooryooggogvoyvy";

    println!("initial distance: {}", day_2_part_1(input));
    println!("best order: {}", day_2_part_2(input));
    println!("max distance: {}", day_2_part_1(&day_2_part_2(input)));
}

fn day_2_part_1(input: &str) -> i32 {
    //ok so we got a repeating string pattern that marks the way, so each letter is at a fixed
    //distance from any other letter.
    let mut waypoint_coords: HashMap<char, i32> = HashMap::new();
    waypoint_coords.insert('r', 0);
    waypoint_coords.insert('o', 1);
    waypoint_coords.insert('y', 2);
    waypoint_coords.insert('g', 3);
    waypoint_coords.insert('b', 4);
    waypoint_coords.insert('v', 5);


    let mut distance = 0;
    let mut current: char ;
    let mut previous = 'r';

    for  ch in input.chars() {
        current = ch;
        if waypoint_coords.contains_key(&ch) {
            if current == previous {
                distance += 6;
            } else {
                let variance = waypoint_coords.get(&current).copied().unwrap_or(0) - waypoint_coords.get(&previous).copied().unwrap_or(0);
                if variance < 0 {
                    distance += 6 + variance;
                } else {
                    distance += variance;
                }
            }
            previous = current;
        }
    }
    distance
}

fn day_2_part_2(input: &str) -> String {
    let best_order = ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut waypoint_reps: HashMap<char, Vec<char>> = HashMap::new();
    for coor in best_order {
            waypoint_reps.insert(coor, vec![]);
    }

    for ch in input.chars() {
        waypoint_reps.get_mut(&ch).unwrap().push(ch);
    }

    let mut final_vect: Vec<char> = vec![];
    for ch in best_order {
        final_vect.append(waypoint_reps.get_mut(&ch).unwrap());
    }

    final_vect.iter().collect()
}
