use std::collections::HashMap;
use std::env;
use std::fs;
use std::os::unix::process::CommandExt;
use std::process::Command;

fn print_usage() {
    // Its more clear using more than one print statement, and it does the same thing anyways
    println!("\n  rember is a tool used for saving and running complex");
    println!("  commands under simpler named entries.");
    println!();
    println!("  Saving:");
    println!("    rember + \"actual command\" name");
    println!("  Removing:");
    println!("    rember - name");
    println!("  Running:");
    println!("    rember name");
    println!("  To list all saved rember entries:");
    println!("    rember -ls");
    println!("  For help again:");
    println!("    rember -h\n");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let bin_path = env::current_exe().expect("Cannot find location of rember binary");
    let rember_data_path = bin_path
        .parent()
        .expect("Cannot find location of rember directory")
        .join("rember.toml");

    if !rember_data_path.exists() {
        println!("No rember.toml file found, creating new one:");
        let rember_data: HashMap<String, String> = HashMap::new();
        let rember_data_toml = toml::to_string_pretty(&rember_data).expect("Failed to create toml");
        fs::write(&rember_data_path, rember_data_toml).expect("Failed to write to file");
        println!("File created successfully!");
    }

    let rember_data_toml =
        fs::read_to_string(&rember_data_path).expect("Could not load rember.toml file");
    let rember_data = toml::from_str::<HashMap<String, String>>(&rember_data_toml)
        .expect("Could not parse data from rember.toml successfully");

    if args.len() < 2 || args[1] == "-h" {
        // display usage
        print_usage();
    } else if args[1] == "-ls" {
        println!("\n{}", rember_data_toml);
    } else if args[1] == "+" {
        // save command

        if args.len() != 4 {
            print_usage();
            return;
        }

        let mut rember_data = rember_data;

        let command = &args[2];
        let name = &args[3];
        rember_data.insert(name.clone(), command.to_string());

        // write to file
        let rember_data_toml = toml::to_string_pretty(&rember_data).expect("Failed to create toml");
        fs::write(&rember_data_path, rember_data_toml).expect("Failed to write to file");
    } else if args[1] == "-" {
        // remove command

        let mut rember_data = rember_data;

        if args.len() != 3 {
            print_usage();
            return;
        } else if !rember_data.contains_key(&args[2]) {
            println!("No command saved under name {}", args[2]);
            return;
        }

        rember_data.remove(&args[2]); // removing entry at name

        // write to file
        let rember_data_toml = toml::to_string_pretty(&rember_data).expect("Failed to create toml");
        fs::write(&rember_data_path, rember_data_toml).expect("Failed to write to file");
    } else {
    // do command

        if args.len() != 2 {
            print_usage();
            return;
        } else if !rember_data.contains_key(&args[1]) {
            println!("No command saved under name {}", args[1]);
            return;
        }

        let _ = Command::new("sh")
            .arg("-c")
            .arg(rember_data.get(&args[1]).expect("Couldnt get name"))
            .exec();

        println!("Could not execute");
    }
}
