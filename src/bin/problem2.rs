use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

fn main() {
    let mut file = open_problem_input_file("problem2input.txt");
    let mut temp_buff = Vec::new();

    match file.read_to_end(&mut temp_buff) {
        Ok(_) => (),
        Err(_) => {
            panic!("Error while attempting to read file.")
        }
    }

    //     //I reverse it here so we can later pop from the back (which is now the front) as Vec does not
    //     //have a pop_front method (Deque does, but I had other conversion issues I didn't want to deal with)
    //     //e.g. file -> "obbv" becomes "vbbo" and as we pop -> "o",
    //     //This is simply a skill issue on my part, not because it's ideal
    temp_buff.reverse();
    //
    //     //Convert the vector of bytes into a string, removing white space so pesky carriage returns/new lines don't interfere
    //
    let commands = match String::from_utf8(temp_buff) {
        Ok(commands) => commands.trim().to_owned(),
        Err(_) => panic!("Error trying to create string from file."),
    };

    let total_distance = find_total_distance_from_commands(commands);

    println!("Total distance travelled is: {total_distance}");

    // convert_available_commands_into_hashmap();
    let total_distance = furthest_distance();
    println!("Total distance is: {total_distance}");
}

fn find_total_distance_from_commands(mut commands: String) -> usize {
    let pattern = vec![
        String::from("r"),
        String::from("o"),
        String::from("y"),
        String::from("g"),
        String::from("b"),
        String::from("v"),
    ];

    let pattern_length = pattern.len();
    let mut total_distance = 0;
    let mut current = 0;
    let mut scout = current + 1;

    while commands.len() > 0 {
        let mut distance = 0;
        let target = match commands.pop() {
            Some(target) => String::from(target),
            None => {
                panic!("No target to search for.");
            }
        };

        if scout == pattern_length {
            scout = 0;
        }

        while pattern[scout] != target {
            distance += 1;
            scout += 1;
            if scout == pattern_length {
                scout = 0;
            }
        }
        distance += 1;
        current = scout;
        scout = current + 1;
        total_distance += distance;
    }

    total_distance
}

//In the second part of the problem, we have to rearrange the colors (commands)
//so that we get the furthest distance depending on what instructions we have available.
//I.e. we're min-maxing. We always start at 'r' and are constrained within ('roygbv').
//We can take advantage of a few things; 1) If the remaining commands contains the color of the current color
//we're on, it should use that (because that is literally the furthest possible to travel). If that isn't available,
//we check if the second furthest possible travelled color is available, and so on; 2) Because there aren't that many commands,
// we can manually list the colors which have the maximum distances travelled depending on what the current position is
//e.g. for the color r, the commands/colors that give the furthest distances are [r, v, b, g, y, o ].
//     for the color o, the commmands/colors that give the furthest distances are [o, r, v, b, g, y ]
//     for the color y, the commands/colors that give the furthest distances are [y, o, r, v, b, g]
//     for the color g, the commands/colors that give the furthest distances are [g, y, o, r, v, b]
//     for the color b, the commands/colors that give the furthest distances are [b, g, y, o, r, v]
//     for the color v, the commands/colors that give the furthest distances are [v, b, g, y, o, r]
// We then construct a new string with those commands in order.
// Because the original order of command doesn't matter anymore (because we're rearranging it), we can use
// a hashmap to keep track of what commands we have to choose from, then remove them as we use them up

fn furthest_distance() -> usize {
    //We always start at 'r'
    let mut current_position = 'r';
    let mut new_commands_list = String::new();

    let commands_with_max_distances = commands_and_their_maximum_distances();

    let mut available_commands = convert_available_commands_into_hashmap();

    println!("Available commands are: {:?}", available_commands);

    //Go through all the possible commands until we run out
    while !available_commands.is_empty() {
        //e.g. available commands is from the program: "vbbr", we start at r
        //so we look up the max distance command for 'r' (which is also 'r' and is available)
        //If the program was "vbb", the next best max distance command for 'r' is 'v'
        //My algorithm is then this: with the current_position, get its corresponding list of max distance colors
        //then starting from highest to lowest, check if it is available
        //if it's available, reduce its count in the available commands, update the current_position to the color just used
        //if it's not available, move to the next max distance and repeat above.
        //
        let max_distances_for_current_position =
            match commands_with_max_distances.get(&current_position) {
                Some(distances) => distances,
                None => {
                    panic!("This should not get here.");
                }
            };

        for distance_color in max_distances_for_current_position {
            //If the available commands has the distance color, we know it has to be the maximum distance (since it's ordered from highest to lowest)
            //so we update the position and the program
            if available_commands.contains_key(distance_color) {
                current_position = *distance_color;
                //Because my distance function assumes the list of commands is reversed, we push to the front
                //TODO make this reversal unnecessary
                new_commands_list.insert(0, current_position);

                //Now we need to update the number of commands
                let mut current_number_of_commands = match available_commands.get(distance_color) {
                    Some(num_commands) => *num_commands,
                    None => panic!(
                        "Error when attempting to retrieve number of commands, which should not be possible."
                    ),
                };

                //There is always at least one command initially (the hashmap initializes this), so if we use it up, we should only go down to zero
                current_number_of_commands = current_number_of_commands - 1;

                //Used it up, remove from the hashmap
                //otherwise, update the hashmap
                if current_number_of_commands == 0 {
                    available_commands.remove(distance_color);
                } else {
                    available_commands.insert(*distance_color, current_number_of_commands);
                }

                //Otherwise, we're done and can exit the loop
                break;
            }
        }
    }

    println!("New commands list is: {new_commands_list}");

    find_total_distance_from_commands(new_commands_list)
}

fn commands_and_their_maximum_distances() -> HashMap<char, [char; 6]> {
    let mut distances = HashMap::new();

    distances.insert('r', ['r', 'v', 'b', 'g', 'y', 'o']);
    distances.insert('o', ['o', 'r', 'v', 'b', 'g', 'y']);
    distances.insert('y', ['y', 'o', 'r', 'v', 'b', 'g']);
    distances.insert('g', ['g', 'y', 'o', 'r', 'v', 'b']);
    distances.insert('b', ['b', 'g', 'y', 'o', 'r', 'v']);
    distances.insert('v', ['v', 'b', 'g', 'y', 'o', 'r']);

    distances
}

fn convert_available_commands_into_hashmap() -> HashMap<char, usize> {
    let mut file = open_problem_input_file("problem2input.txt");
    let mut temp_buff = Vec::new();

    match file.read_to_end(&mut temp_buff) {
        Ok(_) => (),
        Err(_) => {
            panic!("Error while attempting to read file.")
        }
    }

    let trimmed_buffer_iterator = temp_buff.trim_ascii().iter();

    let mut hashmap: HashMap<char, usize> = HashMap::new();
    for command in trimmed_buffer_iterator {
        let command_char = char::from(*command);
        if hashmap.contains_key(&command_char) {
            let current_value = match hashmap.get(&command_char) {
                Some(value) => *value,
                None => {
                    panic!(
                        "Hashmap should have contained the value to reach this point, but does not."
                    );
                }
            };
            hashmap.insert(command_char, current_value + 1);
        } else {
            hashmap.insert(command_char, 1);
        }
    }

    println!("hashmap is : {:?}", hashmap);
    hashmap
}

pub fn open_problem_input_file(filename: &str) -> BufReader<File> {
    let file_path = Path::new("../advent2026/problem_inputs").join(filename);
    let file = File::open(file_path).expect("File path is invalid.");
    BufReader::new(file)
}
