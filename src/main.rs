use std::collections::HashMap;
use std::env;
use std::fs;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::path::PathBuf;

fn print_usage() {
    println!(concat!(
        "\n  rember is a tool used for saving and running complex"
        , "\n  commands under simpler named entries."
        , "\n  Saving:"
        , "\n    rember + \"actual command\" name"
        , "\n  Removing:"
        , "\n    rember - name"
        , "\n  Running:"
        , "\n    rember name"
        , "\n  To list all saved rember entries:"
        , "\n    rember -ls"
        , "\n  For help again:"
        , "\n    rember -h\n"
    ));
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // path to ~/.config/rember/ and create if it doesnt exist
    let config_dir_path = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| {
            let home = env::var_os("HOME")
                .expect("Cannot find home directory");
            PathBuf::from(home)
                .join(".config")
        })
        .join("rember");
    fs::create_dir_all(&config_dir_path)
        .expect("Could not create rember config directory");

    // path to ~/.config/rember/rember.toml to store data and create if it doesnt exist
    let rember_data_path = config_dir_path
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
            // rember stops running after .exec instead running only the saved command

        println!("Could not execute");
        // unreached unless could not execute
    }
}
