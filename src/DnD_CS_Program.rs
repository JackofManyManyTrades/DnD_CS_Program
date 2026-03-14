use std::str::FromStr;
//Required for Parse
use std::fs::File;
use std::io::{self, Write};
use std::fmt::Write as FmtWrite;
//Read and write files precisely.
use rand::Rng;
use rand::seq::SliceRandom;
use std::collections::HashMap;
//Required for download option on web version
//use wasm_bindgen::prelude::*;
//System time for some added flair to the random generation. Heck, let's have some fun with it.
use std::time::{SystemTime, Duration, Instant};
use chrono::{Local, Timelike, Datelike};
use std::thread::sleep;
//json stuff
use serde::{Serialize, Deserialize};
//enum randomizer
use enum_derive::Rand;
//UI stuff
use eframe::egui;
//Time based random options:
fn system_minute_even() -> bool {
    let now = Local::now();   // system local time
    let minute = now.minute();
    minute % 2 == 0
}

fn rand_time(number : i32) -> i32 {
    let now = Local::now();   // system local time
    let mut minute = now.minute() as i32;
    while minute > number {
        minute = minute / 2;
    }
    minute
}


//Stat roller:
fn roll_4d6() -> i32 {
    let mut rng = rand::rng();

    let mut rolls: Vec<i32> =
        (0..4).map(|_| rng.random_range(1..=6)).collect();

    rolls.sort();                 // lowest → highest
    rolls.iter().skip(1).sum()    // drop lowest
}

//1d4 roller.
fn roll_1d4() -> i32 {
    let mut rng = rand::rng();
    rng.random_range(1..=4)
}

//1d6 roller.
fn roll_1d6() -> i32 {
    let mut rng = rand::rng();
    rng.random_range(1..=6)
}
//1d8 roller.
fn roll_1d8() -> i32 {
    let mut rng = rand::rng();
    rng.random_range(1..=8)
}
//1d10 roller.
fn roll_1d10() -> i32 {
    let mut rng = rand::rng();
    rng.random_range(1..=10)
}
//1d12 roller.
fn roll_1d12() -> i32 {
    let mut rng = rand::rng();
    rng.random_range(1..=12)
}

// Roll 8 stats, minimum 10 each
fn stat_roll() -> Vec<i32> {
    let mut stat_roll_results = Vec::new();

    while stat_roll_results.len() < 8 {
        let roll = roll_4d6();

        if roll >= 10 {
            stat_roll_results.push(roll);
        }
    }

    stat_roll_results
}

fn read_stat(name: &str) -> i32 {
    loop {
        println!("Enter {}:", name);
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        if let Ok(val) = input.trim().parse::<i32>() {
            return val;
        }

        println!("Invalid number, try again.");
    }
}

fn ability_modifier(score: i32) -> i32 {
    ((score as f32 - 10.0) / 2.0).floor() as i32
}

fn read_string(prompt: &str) -> String {
    println!("{}", prompt);

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    input.trim().to_string()
}

fn read_i32(prompt: &str) -> i32 {
    loop {
        println!("{}", prompt);

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => return val,
            Err(_) => println!("Invalid number, try again."),
        }
    }
}

//Several sections, notably the io segments were mostly replaced by fuctions or simplified in later coding.  
//I kept the legacy code in some places to show the different methods and to demonstrate improved skill

fn load_species_registry(path: &str) -> io::Result<Vec<Species>> {
    let mut registry = Vec::new();
    let entries = fs::read_dir(path)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        
        if path.extension().and_then(|s| s.to_str()) == Some("json") {
            let content = fs::read_to_string(path)?;
            let species: Species = serde_json::from_str(&content)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            registry.push(species);
        }
    }
    Ok(registry)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Size {
    Fine,
    Diminutive,
    Tiny,
    Small,
    Medium,
    Large,
    Huge,
    Gargantuan,
    Colossal,
}

const BAR_WIDTH: usize = 30;

 //Progress bar function: 
                   fn run_progress_bar(stage: i32, bar_width: usize) {

                        let filled = ((stage as f32 / bar_width as f32) * bar_width as f32) as usize;
                        let empty = bar_width - filled;
                        let bar = format!(
                            "[{}{}] {:3}%",
                            "=".repeat(filled),
                            " ".repeat(empty),
                            stage
                        );
                        print!("\r{}", bar);
                        io::stdout().flush().unwrap();
                        sleep(Duration::from_millis(50));
                    }

//Add all the automatic structures here
/*
fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Character Builder",
        options,
        Box::new(|_cc| Box::new(CharacterApp::default())),
    )
}

#[derive(Default)]
struct CharacterApp {
    character_name:String,
    level: i32,
}

impl eframe::App for CharacterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Random Character Creator");
            ui.horizontal(|ui| {
                ui.label("Name:");
                ui.text_edit_singleline(&mut self.character_name);
            });
            ui.add(egui::Slider::new(&mut self.level, 1..=20).text("Level: "));
            ui.separator();
        })
    }
}
            //unfinished segment

//Other unfinished UI stuff
//Scrollable output window
egui::ScrollArea::Vertical().show(ui, |ui| {
    ui.label(&self.output_text);
});
*/
//Temp fnmain:
fn main () {

//Debug random bool
    if system_minute_even() {
        println!("System minute is EVEN");
    } else {
        println!("System minute is ODD");
    }

let mut file_path = "C:/Users/StellaDraco/dnd_sheet.txt";
//Rolling stats in case they will be needed: 
let mut stats: Vec<i32>;
let mut stat_counter = 0;

loop {
                stats = stat_roll();
                stat_counter += 1;
                if stat_counter >= 7 {
                    break;
                };
}

//String variables for output:
let mut scratch_string1 = String::new();
let mut scratch_string2 = String::new();
let mut scratch_string3 = String::new();
let mut scratch_string4 = String::new();
let mut scratch_string5 = String::new();
let mut scratch_string6 = String::new();
let mut scratch_string7 = String::new();
let mut scratch_string8 = String::new();
let mut scratch_string9 = String::new();
let mut scratch_string10 = String::new();
let mut scratch_string11 = String::new();
let mut scratch_string12 = String::new();
let mut scratch_string13 = String::new();
let mut scratch_string14 = String::new();
let mut scratch_string15 = String::new();
let mut scratch_string16 = String::new();
let mut scratch_string17 = String::new();
let mut scratch_string18 = String::new();
let mut scratch_string19 = String::new();
let mut scratch_string20 = String::new();
let mut scratch_string21 = String::new();
let mut scratch_string22 = String::new();
let mut scratch_string23 = String::new();
let mut scratch_string24 = String::new();
let mut scratch_string25 = String::new();
let mut scratch_string26 = String::new();
let mut scratch_string27 = String::new();
let mut scratch_string28 = String::new();
let mut scratch_string29 = String::new();
let mut scratch_string30 = String::new();
let mut auto_string1 = String::new();
let mut auto_string2 = String::new();
let mut auto_string3 = String::new();
let mut auto_string4 = String::new();
let mut auto_string5 = String::new();
let mut auto_string6 = String::new();
let mut auto_string7 = String::new();
let mut auto_string8 = String::new();
let mut auto_string9 = String::new();
let mut auto_string10 = String::new();
let mut auto_string11 = String::new();
let mut auto_string12 = String::new();
let mut auto_string13 = String::new();
let mut auto_string14 = String::new();
let mut auto_string15 = String::new();
let mut auto_string16 = String::new();
let mut auto_string17 = String::new();
let mut auto_string18 = String::new();
let mut auto_string19 = String::new();
let mut auto_string20 = String::new();
let mut auto_string21 = String::new();
let mut auto_string22 = String::new();
let mut auto_string23 = String::new();
let mut auto_string24 = String::new();
let mut auto_string25 = String::new();
let mut auto_string26 = String::new();
let mut auto_string27 = String::new();
let mut auto_string28 = String::new();
let mut auto_string29 = String::new();
let mut auto_string30 = String::new();

//Progress Bar: 
let mut stage : i32 = 0;

//Species enums and stat changes for auto gen:
//Level 1 has 21, Level 5 has 29, Level 10 has 35, Level 15 has 45
enum Level_One_Species {
    Human,
    Dwarf,
    Elf,
    Halfling,
    Gnome,
    Half_Elf,
    Half_Orc,
    Dragonborn,
    Changeling,
    Faun,
    Goblin,
    Hellbred,
    Kenku,
    Kobold,
    Lupin,
    Neraphim,
    Nezumi,
    Raptoran,
    Vanara,
    Spellscale,
    Tibbit,
    Warforged,
};

enum Level_Five_Species {
    Human,
    Dwarf,
    Elf,
    Halfling,
    Gnome,
    Half_Elf,
    Half_Orc,
    Dragonborn,
    Changeling,
    Faun,
    Goblin,
    Hellbred,
    Kenku,
    Kobold,
    Lupin,
    Neraphim,
    Nezumi,
    Raptoran,
    Vanara,
    Spellscale,
    Tibbit,
    Warforged,
    Hengeyokai,
    Drow,
    Tiefling,
    Catfolk,
    Goliath,
    Lizardfolk,
    Gnoll,
    Half_Dragon,
};

enum Level_Ten_Species {
    Human,
    Dwarf,
    Elf,
    Halfling,
    Gnome,
    Half_Elf,
    Half_Orc,
    Dragonborn,
    Changeling,
    Faun,
    Goblin,
    Hellbred,
    Kenku,
    Kobold,
    Lupin,
    Neraphim,
    Nezumi,
    Raptoran,
    Vanara,
    Spellscale,
    Tibbit,
    Warforged,
    Hengeyokai,
    Drow,
    Tiefling,
    Catfolk,
    Goliath,
    Lizardfolk,
    Gnoll,
    Half_Dragon,
    Centaur,
    Minotaur,
    Phoelarch,
    Pixie,
    Gargoyle,
    Necropolitan,
    Hound_Archon,
    Black_Dragon10,
    Blue_Dragon10,
    Brass_Dragon10,
    Copper_Dragon7,
};

enum Level_Fifteen_Species {
    Human,
    Dwarf,
    Elf,
    Halfling,
    Gnome,
    Half_Elf,
    Half_Orc,
    Dragonborn,
    Changeling,
    Faun,
    Goblin,
    Hellbred,
    Kenku,
    Kobold,
    Lupin,
    Neraphim,
    Nezumi,
    Raptoran,
    Vanara,
    Spellscale,
    Tibbit,
    Warforged,
    Hengeyokai,
    Drow,
    Tiefling,
    Catfolk,
    Goliath,
    Lizardfolk,
    Gnoll,
    Half_Dragon,
    Centaur,
    Minotaur,
    Phoelarch,
    Pixie,
    Gargoyle,
    Necropolitan,
    Hound_Archon,
    Black_Dragon10,
    Blue_Dragon10,
    Brass_Dragon10,
    Copper_Dragon7,
    Silver_Dragon14,
    Gold_Dragon12,
    Bronze_Dragon13,
    Red_Dragon15,
    Green_Dragon13,
};

//Setting up the Weapon structure here
 #[derive(Clone, Eq, PartialEq, Debug)]
                struct Weapon {
                    name: String,
                    attack_bonus: i32,
                    damage: String,
                    critical: String,
                    dtype: String,
                    range: String,
                    category: String,
                    notes: String,
                }
//For species, create a structure and populate it, 
//the species isn't leveling up, just gaining class levels
 #[derive(Clone, Eq, PartialEq, Debug)]
struct Species {
    id: i32,
    name: String,
    phb_race: bool,
    species_ecl: i32,
    undead_bool: bool,
    shield_use_bool: bool,
    can_wear_armor: bool,
    humanoid_bool: bool, //for armor worn and barding cost
    grapple_bonus: i32,
    human_skill_bool: bool,
    description: Vec<String>,
    bab_skill_feat: [i32;4], //bab increase, a x (b + Int), feat increase
    species_stats: [i32;6],
    size: Size,
    base_speed: i32,
    add_speeds: HashMap<String,i32>,
    skill_bonus: HashMap<String,i32>,
    save_bonus: [i32; 3],
    languages: String,
    nat_armor: i32,
    hd_and_sides: [i32; 3],
    height_weight_age: [i32; 6], //min and (max-min) of each
    rdamred: String,
    r_resist: Vec<String>,
    weapons: Vec<Weapon>,
    r_traits: Vec<String>,
    rage_bool: bool,
    rage: [i32; 4], //per day, duration, stat bonus, ac penalty
    turn_bool: bool,
    turn: [i32; 3], //per day, check mod, turning damage
}

let no_weapon = Weapon {
    name: "None".to_string(),
    attack_bonus: 0,
    damage: "1d3".to_string(),
    critical: "x2".to_string(),
    dtype: "S".to_string(),
    range: "0".to_string(),
    category: "melee".to_string(),
    notes: "None".to_string(),
};

let d3_claw = Weapon {
    name: "Claw".to_string(),
    attack_bonus: 0,
    damage: "1d3".to_string(),
    critical: "x2".to_string(),
    dtype: "S".to_string(),
    range: "0".to_string(),
    category: "melee".to_string(),
    notes: "None".to_string(),
};

let d4_claw = Weapon {
    name: "Claw".to_string(),
    attack_bonus: 0,
    damage: "1d4".to_string(),
    critical: "x2".to_string(),
    dtype: "S".to_string(),
    range: "0".to_string(),
    category: "melee".to_string(),
    notes: "None".to_string(),
};

let d4_bite = Weapon {
    name: "Bite".to_string(),
    attack_bonus: 0,
    damage: "1d4".to_string(),
    critical: "x2".to_string(),
    dtype: "P".to_string(),
    range: "0".to_string(),
    category: "melee".to_string(),
    notes: "None".to_string(),
};

let d4_wing = Weapon {
    name: "Wing".to_string(),
    attack_bonus: 0,
    damage: "1d4".to_string(),
    critical: "x2".to_string(),
    dtype: "B".to_string(),
    range: "0".to_string(),
    category: "melee".to_string(),
    notes: "None".to_string(),
};

let d6_bite = Weapon {
    name: "Bite".to_string(),
    attack_bonus: 0,
    damage: "1d6".to_string(),
    critical: "x2".to_string(),
    dtype: "P".to_string(),
    range: "0".to_string(),
    category: "melee".to_string(),
    notes: "None".to_string(),
};

let d6_claw = Weapon {
    name: "Claw".to_string(),
    attack_bonus: 0,
    damage: "1d6".to_string(),
    critical: "x2".to_string(),
    dtype: "S".to_string(),
    range: "0".to_string(),
    category: "melee".to_string(),
    notes: "None".to_string(),
};

let d6_gore = Weapon {
    name: "Gore".to_string(),
    attack_bonus: 0,
    damage: "1d6".to_string(),
    critical: "x2".to_string(),
    dtype: "P".to_string(),
    range: "0".to_string(),
    category: "melee".to_string(),
    notes: "None".to_string(),
};

let d6_wing = Weapon {
    name: "Wing".to_string(),
    attack_bonus: 0,
    damage: "1d6".to_string(),
    critical: "x2".to_string(),
    dtype: "B".to_string(),
    range: "0".to_string(),
    category: "melee".to_string(),
    notes: "None".to_string(),
};

let d4_slam = Weapon {
    name: "Slam".to_string(),
    attack_bonus: 0,
    damage: "1d4".to_string(),
    critical: "x2".to_string(),
    dtype: "P".to_string(),
    range: "0".to_string(),
    category: "melee".to_string(),
    notes: "None".to_string(),
};

let d8_claw = Weapon {
    name: "Claw".to_string(),
    attack_bonus: 0,
    damage: "1d8".to_string(),
    critical: "x2".to_string(),
    dtype: "S".to_string(),
    range: "0".to_string(),
    category: "melee".to_string(),
    notes: "None".to_string(),
};

let d8_bite = Weapon {
    name: "Bite".to_string(),
    attack_bonus: 0,
    damage: "1d8".to_string(),
    critical: "x2".to_string(),
    dtype: "P".to_string(),
    range: "0".to_string(),
    category: "melee".to_string(),
    notes: "None".to_string(),
};

let d8_gore = Weapon {
    name: "Gore".to_string(),
    attack_bonus: 0,
    damage: "1d8".to_string(),
    critical: "x2".to_string(),
    dtype: "P".to_string(),
    range: "0".to_string(),
    category: "melee".to_string(),
    notes: "None".to_string(),
};

let d8_tail = Weapon {
    name: "Tail Slap".to_string(),
    attack_bonus: 0,
    damage: "1d8".to_string(),
    critical: "x2".to_string(),
    dtype: "B".to_string(),
    range: "0".to_string(),
    category: "melee".to_string(),
    notes: "None".to_string(),
};

let twod6_bite = Weapon {
    name: "Bite".to_string(),
    attack_bonus: 0,
    damage: "2d6".to_string(),
    critical: "x2".to_string(),
    dtype: "P".to_string(),
    range: "0".to_string(),
    category: "melee".to_string(),
    notes: "None".to_string(),
};

//Half dragon element vectors
let acid_line = "Breath weapon: 60ft. line of acid";
let lightning_line = "Breath weapon: 60ft. line of lightning";
let acid_cone = "Breath weapon: 30ft. cone of acid (corrosive gas)";
let fire_cone = "Breath weapon: 30ft. cone of fire";
let cold_cone = "Breath weapon: 30ft. cone of cold";
let fire_line = "Breath weapon: 60ft. line of fire";

let acid_immune = Vec::new();
acid_immune = ["Immune to acid"];
let lightning_immune = Vec::new();
lightning_immune = ["Immune to electricity"];
let cold_immune = Vec::new();
cold_immune = ["Immune to cold"];
let fire_immune = Vec::new();
fire_immune = ["Immune to fire"];

println!("Do you want this program to generate a complete, fully random character sheet? (Please type 'yes' or 'no.')");
println!("If not, you can fill out the sheet yourself, and it can still generate stats and other numeric values.");
let ui_random_or_not = String::new();
 io::stdin()
        .read_line(&mut ui_random_or_not)
        .expect("Failed to read random or not choice.");

if ui_random_or_not.to_lowercase().contains(yes) {
                    let a_name = read_string("Please enter a name for the character.");
                    let a_level = read_i32("Please enter the desired level (max of 20).");
                    let phb_only = read_string("Limit options to PHB choices?  (Please enter 'yes' or 'no'.)");
                    let phb_only_bool: bool = if phb_only.contains("yes");
                    let a_gender = read_string("Please choose a gender.  Options are 'male', 'female', or 'other'.")
                    //Change this once the UI button for roll order is working
                    let static_order = false;
                    //Button for "Only PHB races"
                    //Button for "Leave abilities in the order they were rolled"

                    /*
                    //Progress bar (will repeat):
                    println!("Generating character...");
                        for stage in 0..=100 {
                            run_progress_bar(stage);
                        }
                    stage += 1;
                    */

                   //For a rough personality, includes Virtue/Vice, but mostly blank
                   let virtue_rnd =  rand::rng();
                        rng.random_range(1..=7);
                   let vice_rnd =  rand::rng();
                        rng.random_range(1..=7);
                   let virtue = match virtue_rnd {
                        1 => "Faith",
                        2 => "Hope",
                        3 => "Charity",
                        4 => "Justice",
                        5 => "Prudence",
                        6 => "Fortitude",
                        7 => "Temperance",
                        _ => "Guardian",
                   };
                   let vice = match vice_rnd {
                        1 => "Wrath",
                        2 => "Pride",
                        3 => "Lust",
                        4 => "Greed",
                        5 => "Envy",
                        6 => "Sloth",
                        7 => "Gluttony",
                        _ => "Avarice",
                   };
                   
                   //Species: 
                   //Load species from the directory
                   let all_species = load_species_registry("Species information")?;

                   //restrict by level or phb only
                   let mut species_rng = rand::thread_rng();

                   let pool: Vec<&Species> = all_species
                    .iter()
                    .filter(|s| {
                        let level_match = s.species_ecl < a_level;
                        let phb_check = if phb_only {s.phb_race} else {true};
                        level_match && phb_check
                    })
                    .collect();

                    //Debug check
                    if let Some(chosen) = pool.choose(&mut rng) {
                    println!("At Level {}, the character is a {}", a_level, chosen.name);
                    } else {
                    println!("No species found matching those criteria.");
                    }

                    let mut chosen_species = Species::new();
                    chosen_species = chosen.clone();

                    //Debug print
                    println!("Random Species: name: {}, details: {}, {}, {}, {}", chosen_species.name, chosen_species.size, chosen_species.bab_skill_feat[0], chosen_species.bab_skill_feat[1], chosen_species.r_traits[0]);
                    
                    let half_dragon_rnd: i32 = 0;

                    if chosen_species.name == "Half-dragon" {
                        half_dragon_rnd = rng.random_range(1..=10);
                        match half_dragon_rnd {
                            1 => &species.name.push_str(" (Black)")
                                a_resist = acid_immune,
                                a_feats.push(acid_line),
                                //Fix this for all of these and declare feats and resistance variables above this
                            2 => &species.name.push_str(" (Blue)")
                                &species.r_resist = lightning_immune
                                &species.r_traits.push(lightning_line),
                            3 => &species.name.push_str(" (Green)")
                                &species.r_resist = acid_immune
                                &species.r_traits.push(acid_cone),
                            4 => &species.name.push_str(" (Red)")
                                &species.r_resist = fire_immune
                                &species.r_traits.push(fire_cone),
                            5 => &species.name.push_str(" (White)")
                                &species.r_resist = cold_immune
                                &species.r_traits.push(cold_cone),
                            6 => &species.name.push_str(" (Brass)")
                                &species.r_resist = fire_immune
                                &species.r_traits.push(fire_line),
                            7 => &species.name.push_str(" (Bronze)")
                                &species.r_resist = lightning_immune
                                &species.r_traits.push(lightning_line),
                            8 => &species.name.push_str(" (Copper)")
                                &species.r_resist = acid_immune
                                &species.r_traits.push(acid_line),
                            9 => &species.name.push_str(" (Gold)")
                                &species.r_resist = fire_immune
                                &species.r_traits.push(fire_cone),
                            10 => &species.name.push_str(" (Silver)")
                                &species.r_resist = cold_immune
                                &species.r_traits.push(cold_cone),
                        };
                    };

                    //Class: 
                    let mut total_class_levels = a_level - species.level_adjust; //currently in Species hd_sides[2]
                    let mut remaining_class_levels = total_class_levels;
                    let class_levels = a_level - species.level_adjust; //REMEMBER, this INCLUDES racial hd!
                    //add class levels and subtract amount added from remaining class levels until 0

                    //needs a json, so do this after species.  Probably random number, then add levels?
                    //Maybe add if statements to optimize a bit

                    //Alignment: 
                    let align_rng = rand_time(9);
                    let a_align = match align_rng {
                        1 => "LG",
                        2 => "NG",
                        3 => "CG",
                        4 => "LN",
                        5 => "N",
                        6 => "CN",
                        7 => "LE",
                        8 => "NE",
                        9 => "CE",
                        _ | 0 => "N"
                    };

                    //Diety: 
                    let mut a_deity = String::new();

                    enum LG_Deities {
                        Bahamut,
                        Moradin,
                        Anubis,
                        Yondalla,
                        Tyr,
                        Clangeddin_Silverbeard,
                        Osiris,
                        Avoreen,
                        Koriel,
                        Torm,
                        Shekinester,
                        Qotal,
                        None
                    };

                    enum NG_Dieties {
                        Artemis,
                        Balder,
                        Odin,
                        Pelor,
                        Lathander,
                        Mielikki,
                        Chauntea,
                        Baravar_Cloakshadow,
                        Eldath,
                        Enlil,
                        Freya,
                        Hathor,
                        Tamara,
                        Tefnut,
                        Heward,
                        Hiatea,
                        Hephaestus,
                        Isis,
                        Tefnut,
                        Deneir,
                        Stronmaus,
                        Watil,
                        None
                    };

                    enum CG_Dieties {
                        Agni,
                        Anhur,
                        Apollo,
                        Lliira,
                        Lurue,
                        Balador,
                        Corellon,
                        Odin,
                        Daghdha,
                        Selune,
                        Sharess,
                        Some,
                        Sune,
                        Shekinester,
                        Sharindlar,
                        Diancastra,
                        Titania,
                        Tymora,
                        Utu,
                        Valkur,
                        Haku,
                        Hermes,
                        Hlal,
                        Idun,
                        Zeus,
                        None
                    };

                    enum LN_Dieties {
                        Anubis,
                        Primus,
                        Enki,
                        Hades,
                        Heimdall,
                        Hoar,
                        Raven_Queen,
                        Re,
                        Red_Knight,
                        Savras,
                        Siamorphe,
                        Jergal,
                        Kelemvor,
                        Marduk,
                        Mystra,
                        Ulutiu,
                        Urogalan,
                        Yama,
                        None
                    };

                    enum N_Dieties {
                        Akadi,
                        Artemis,
                        Asgorath,
                        Astilabor,
                        Bes,
                        Brandobaris,
                        Ki,
                        Kossuth,
                        Kukul,
                        Lugh,
                        Maztica,
                        Oghma,
                        Celestian,
                        Cerunnos,
                        Chronepsis,
                        Caoimhin,
                        Quorlinn,
                        Ramman,
                        Remnis,
                        Sardior,
                        Semuanya,
                        Silvanus,
                        Skerrit,
                        Eadro,
                        Dunatis,
                        Daghdha,
                        Essylliss,
                        Ferrix,
                        Gaea,
                        Geb,
                        Goibhniu,
                        Gond,
                        Grumbar,
                        Tyche,
                        Thoth,
                        Tharmekhul,
                        Ubtao,
                        Verenestra,
                        Vergadain,
                        Waukeen,
                        Ishtar,
                        Ioun,
                        Karsus,
                        None
                    };

                    enum CN_Dieties {
                        Agni,
                        Lugh,
                        Mystyl,
                        Nula,
                        Pan,
                        Parrafaire,
                        Poseidon,
                        Eha,
                        Freya,
                        Damh,
                        Gerron,
                        Garagos,
                        Shevarash,
                        Shaundakul,
                        Task,
                        Tapann,
                        Tempus,
                        Uthgar,
                        Ibrandul,
                        Hlal,
                        Hanseath,
                        Leira,
                        None,
                    };

                    enum LE_Dieties {
                        Asmodeus,
                        Azul,
                        Bahgtru,
                        Bane,
                        Bhaal,
                        Gaknulak,
                        Laduguer,
                        Loviatar,
                        Luthic,
                        Maanzecorian,
                        Null,
                        Ravanna,
                        Sekolah,
                        Set,
                        Surtur,
                        Shekinester,
                        Tiamat,
                        Hades,
                        Hecate,
                        Ilneval,
                        Nerull,
                        Ianna,
                        Jergal,
                        Kurtulmak,
                        Vecna,
                        None
                    };

                    enum NE_Dieties {
                        Shar,
                        Myrkul,
                        Mask,
                        Auril,
                        Velsharoon,
                        Tharizdun,
                        Abbathor,
                        Blibdoolpoolp,
                        Apep,
                        Camazotz,
                        Panzuriel,
                        Xammux,
                        Yurtrus,
                        Luthic,
                        Kuraulyek,
                        None
                    };

                    enum CE_Dieties {
                        Lolth, 
                        Tiamat,
                        Apep,
                        Loki,
                        Luthic,
                        Merrshaulk,
                        Baphomet,
                        Cronus,
                        Ragarra,
                        Set,
                        Shakak,
                        Garagos,
                        Sneel,
                        Talona,
                        Garyx,
                        Gruumsh,
                        Thrym,
                        Vaprak,
                        Yeenoghu,
                        Zaltec,
                        Kozah,
                        Kali,
                        Cyric,
                        Demogorgon,
                        Talos,
                        Umberlee,
                        Malar,
                        Beshaba,
                        None
                    };

                    let mut rng2 = rand::thread_rng();
                    match a_align {
                        "LG" => a_diety = LG_Deities::iter().choose(&mut rng2).unwrap().to_string(),
                        "NG" => a_diety = NG_Deities::iter().choose(&mut rng2).unwrap().to_string(),
                        "CG" => a_diety = CG_Deities::iter().choose(&mut rng2).unwrap().to_string(),
                        "LN" =>  a_diety = LN_Deities::iter().choose(&mut rng2).unwrap().to_string(),
                        "N" =>  a_diety = N_Deities::iter().choose(&mut rng2).unwrap().to_string(),
                        "CN" =>  a_diety = CN_Deities::iter().choose(&mut rng2).unwrap().to_string(),
                        "LE" =>  a_diety = LE_Deities::iter().choose(&mut rng2).unwrap().to_string(),
                        "NE" =>  a_diety = NE_Deities::iter().choose(&mut rng2).unwrap().to_string(),
                        "CE" => a_diety = CE_Deities::iter().choose(&mut rng2).unwrap().to_string(),
                        _ => a_diety = N_Deities::iter().choose(&mut rng2).unwrap().to_string(),
                    };

                    stage += 1;
                    //Height: 
                    let height1 = chosen_species.height_weight_age[0];
                    let height2 = chosen_species.height_weight_age[1];
                    let height3 = rand::thread_rng(0..height2);
                    let height4 = rand::thread_rng(0..12);
                    let a_height = format!("{} feet, {} inches", (height1 + height3).to_string(), height4.to_string());

                    //Weight: 
                    let weight1 = chosen_species.height_weight_age[2];
                    let weight2 = chosen_species.height_weight_age[3];
                    let weight3 = rand::thread_rng(0..weight2);
                    let weight4 = rand::thread_rng(0..12);
                    let a_weight = format!("{} pounds, {} ounces", (weight1 + weight3).to_string(), weight4.to_string());

                    stage += 1;
                    //Title: 
                    let mut a_title = String::new();
                    let mut title_rng1 = rand::thread_rng(1..15);
                    let mut title_rng2 = rand::thread_rng(1..12);
                    if a_gender.contains("female") {match title_rng1 {
                        1 => a_title.push("Queen of "),
                        2 => a_title.push("Princess of "),
                        3 => a_title.push("Lady of "),
                        4 => a_title.push("Duchess of "),
                        5 => a_title.push("Woman of "),
                        6 => a_title.push("Baroness of "),
                        7 => a_title.push("Terror of "),
                        8 => a_title.push("Envoy of "),
                        9 => a_title.push("Hero of "),
                        10 => a_title.push("Scourge of "),
                        11 => a_title.push("Last Survivor of "),
                        12 => a_title.push("Champion of "),
                        13 => a_title.push("Blight of "),
                        14 => a_title.push("Wizard of "),
                        15 => a_title.push("Embarassment of ")
                    }} else if a_gender.contains("male") {match title_rng1 {
                        1 => a_title.push("King of "),
                        2 => a_title.push("Prince of "),
                        3 => a_title.push("Lord of "),
                        4 => a_title.push("Duke of "),
                        5 => a_title.push("Man of "),
                        6 => a_title.push("Baron of "),
                        7 => a_title.push("Terror of "),
                        8 => a_title.push("Envoy of "),
                        9 => a_title.push("Hero of "),
                        10 => a_title.push("Scourge of "),
                        11 => a_title.push("Last Survivor of "),
                        12 => a_title.push("Champion of "),
                        13 => a_title.push("Blight of "),
                        14 => a_title.push("Wizard of "),
                        15 => a_title.push("Embarassment of ")
                    }} else {match title_rng1 {
                        1 => a_title.push("Ruler of "),
                        2 => a_title.push("Legend of "),
                        3 => a_title.push("Creature of "),
                        4 => a_title.push("Herald of "),
                        5 => a_title.push("Reckoner of "),
                        6 => a_title.push("Savior of "),
                        7 => a_title.push("Terror of "),
                        8 => a_title.push("Envoy of "),
                        9 => a_title.push("Hero of "),
                        10 => a_title.push("Scourge of "),
                        11 => a_title.push("Last Survivor of "),
                        12 => a_title.push("Champion of "),
                        13 => a_title.push("Blight of "),
                        14 => a_title.push("Wizard of "),
                        15 => a_title.push("Embarassment of ")
                    }};
                    match title_rng2 {
                        1 => a_title.push("Meadowbrook"),
                        2 => a_title.push("Silverdale"),
                        3 => a_title.push("Grandview"),
                        4 => a_title.push("Arbordale"),
                        5 => a_title.push("Lakecrest"),
                        6 => a_title.push("Hook's Passage"),
                        7 => a_title.push("Thieves"),
                        8 => a_title.push("the Innocent"),
                        9 => a_title.push("Many Talents"),
                        10 => a_title.push("Death"),
                        11 => a_title.push("the Night"),
                        12 => a_title.push("the Dawn")
                    };

                    stage += 1;
                    //Backstory is skipped for auto-gen
                    //Or add backstory based on level iterations through alignment options?
                    //Maybe 10 each, maybe as another json file?

                    stage += 1;

                    //EXP calculation: 
                    let mut auto_exp = i32;
                    match a_level {};

                    //Age and birthday
                    let mut a_age = i32;
                    let mut a_birthday = String::new();
                    //Populate birthday with system time Month and Day
                    
                    //Motives: 
                    let mut a_motives = String::new();
                    //Random motives (3) chosen in a random order from arrays based on alignment

                    //Languages: 
                    let mut a_languages = String::new();
                    //Populate with racial languages + iterate through an enum equal to Int mod
                    //check with contains() for each language to avoid duplication

                    //Stats: Strength, Dex, Con, Int, Wis, and Cha.
                    let mut auto_stats: Vec<i32> = stat_roll();
                    //Sort to optimize if desired, check the static stats variable or whatever it's called

                    let a_strength: i32 = *auto_stats.get(0).expect("Stats vector is empty"); 
                    let a_dexterity: i32 = *auto_stats.get(1).expect("Stats vector is empty"); 
                    let a_constitution: i32 = *auto_stats.get(2).expect("Stats vector is empty"); 
                    let a_intelligence: i32 = *auto_stats.get(3).expect("Stats vector is empty"); 
                    let a_wisdom: i32 = *auto_stats.get(4).expect("Stats vector is empty"); 
                    let a_charisma: i32 = *auto_stats.get(5).expect("Stats vector is empty"); 

                    //add species modifiers.
                    //Adjust stats according to the given modifiers.
                    let a_str_adj: i32 = *stat_adjs.get(0).expect("Stats vector is empty"); 
                    let a_dex_adj: i32 = *stat_adjs.get(1).expect("Stats vector is empty"); 
                    let a_con_adj: i32 = *stat_adjs.get(2).expect("Stats vector is empty"); 
                    let a_int_adj: i32 = *stat_adjs.get(3).expect("Stats vector is empty"); 
                    let a_wis_adj: i32 = *stat_adjs.get(4).expect("Stats vector is empty"); 
                    let a_cha_adj: i32 = *stat_adjs.get(5).expect("Stats vector is empty"); 

                    let a_temp_str: i32 = a_strength + a_str_adj;
                    let a_temp_dex: i32 = a_dexterity + a_dex_adj;
                    let a_temp_con:i32 = a_constitution + a_con_adj;
                    let a_temp_int:i32 = a_intelligence + a_int_adj;
                    let a_temp_wis: i32 = a_wisdom + a_wis_adj;
                    let a_temp_cha: i32 = a_charisma + a_cha_adj;

                    let a_strength: i32 = a_temp_str; 
                    let a_dexterity: i32 = a_temp_dex; 
                    let a_constitution: i32 = a_temp_con; 
                    let a_intelligence: i32 = a_temp_int; 
                    let a_wisdom: i32 = a_temp_wis; 
                    let a_charisma: i32 = a_temp_cha; 

                    //Modifier code:
                    let mut a_str_mod = ability_modifier(a_strength);
                    let mut a_dex_mod = ability_modifier(a_dexterity);
                    let mut a_con_mod = ability_modifier(a_constitution);
                    let mut a_int_mod = ability_modifier(a_intelligence);
                    let mut a_wis_mod = ability_modifier(a_wisdom);
                    let mut a_cha_mod = ability_modifier(a_charisma);

                    //Hit dice collection: 
                    //species hd (check sides number too) + each class hd and sides
                    let mut a_hd_amounts: Vec<i32> = Vec::new();
                    let mut a_base_hp: i32 = 0;
                    let mut a_hp: i32 = 0;
                    //d4, d6, d8, d10, d12
                    let a_d4_amount: i32 = 0;
                    let a_d6_amount: i32 =  0;
                    let a_d8_amount: i32 =  0;
                    let a_d10_amount: i32 = 0;
                    let a_d12_amount: i32 =  0;

                    let a_con_add: i32 = (((a_level as f32) + (total_class_levels as f32)) * (a_con_mod as f32)).floor() as i32;

                           let a_d4_amount: i32 = *a_hd_amounts.get(0).expect("Stats vector is empty"); 
                           let a_d6_amount: i32 = *a_hd_amounts.get(1).expect("Stats vector is empty"); 
                           let a_d8_amount: i32 = *a_hd_amounts.get(2).expect("Stats vector is empty"); 
                           let a_d10_amount: i32 = *a_hd_amounts.get(3).expect("Stats vector is empty"); 
                           let a_d12_amount: i32 = *a_hd_amounts.get(4).expect("Stats vector is empty"); 

                            for _ in 0..a_d4_amount {
                                a_base_hp += roll_1d4();
                            }
                            for _ in 0..a_d6_amount {
                                a_base_hp += roll_1d6();
                            }
                            for _ in 0..a_d8_amount {
                                a_base_hp += roll_1d8();
                            }
                            for _ in 0..a_d10_amount {
                                a_base_hp += roll_1d10();
                            }
                            for _ in 0..a_d12_amount {
                                a_base_hp += roll_1d12();
                            }
                           a_hp = a_con_add + a_base_hp;
                        
                        //declare and calc total gold
                        // should be a_level match statement
                        let mut a_total_gold = i32;

                        //Feats: 
                        //Use class, race, stats, and HP to determine
                        //Add species feats (hd bab_skill_feat[3])
                        //For Hellbreds: Devil-touched feats must be added, they get one at 4 HD and one at 14 HD
                        /* at 14 HD "Devil's Stamina: Gain 2hp per devil-touched feat you have, 1/day fast healing equal to devil-touched feats for 5 rounds"
                        at 4 HD check Cha 13, Wis 15, or Con 15: 
                        Cha 13: "Devil's Aura: Create an aura of fear for 1 round"
                        Wis 15: "Devil's Sight: Gain darkvision 60ft and blindsight 30ft. for 5 rounds 1/day per devil-touched feat you have."
                        Con 15: "Devil's Flesh: Gain bonus to natural armor and Intimidate based on the number of devil-touched feats you have." */
                        let mut feat_number = 0;

                        let mut a_feats : Vec<String> = Vec::new();
                        for t in &species.r_traits {
                            a_feats.push_str(t);
                            a_feats.push_str(", ");
                        };
                            loop {
                                  let mut feat = String::new();

                                  a_feats.push(feat);
                                  feat_number = - 1;
                                  if feat_number == 0 {
                                      break;
                                  }
                                };


                        //After feats are assigned, add any bonuses due to feats
                        //Improved Toughness and that racial trait that grant +1 HP per level
                        //add (species.hd + class_levels) to hp

                        //Add armor and shield
                        //check if armor can be worn, then check if humanoid or not
                        //select armor based on class.  
                        //IN CLASS: have a list of all armor by name that can be worn
                        //MATCH class armor name to named armor and reroll if not on list
                        //deduct armor cost from a_total_gold
                        //check if shield can be carried
                        //deduct shield cost from a_total_gold
                        //obviously, for both, make sure a_total_gold > cost

                        let mut a_armor: Vec<i32> = Vec::new();
                        let mut a_shield: Vec<i32> = Vec::new();
                        let mut a_armor_name = String::new();
                        let mut a_shield_name = String::new();
                        //for each:
                        //armor name, max dex, check penalty, weight, cost
                        //check that weight is okay with str

                        //Calculate AC
                        let mut a_ac: i32 = 0;
                        let mut a_acdex: i32 = 0;
                        let mut a_nat: i32 = species.nat_armor;
                        let mut a_deflect: i32 = 0;
                        let mut a_misc:i32 = 0;

                        if a_armor[1] < a_dex_mod {
                            a_acdex = *a_armor.get(1).expect("Armor vector is empty"); 
                        } else {
                            a_acdex = a_dex_mod;
                        }

                        if a_shield[1] < a_dex_mod {
                            a_acdex = *a_shield.get(1).expect("Armor vector is empty"); 
                        } else {
                            a_acdex = a_dex_mod;
                        }

                        //Add any misc, deflection, etc. bonuses?  Or add later?
                       
                       //Speeds:
                      let mut a_speeds: HashMap<String, i32> = &species.add_speeds;
                      let mut a_base_speed = species.base_speed;
                      //if monk/other increases, add that here?

                      //Damage Reduction, resistances, and immunities: 
                      let mut a_damred = String::new();
                      a_damred = &species.rdamred;
                      let mut a_resistances = String::new();
                      for resistances in &species.r_resist{
                          a_resistances.push_str(resistances);
                          a_resistances.push_str(", ");
                      }

                     //Weapons and attacks:
                    let mut a_weapons: Vec<Weapon> = Vec::new();
                    //add species weapons to the vector
                    //IN CLASS: list of weapon options by name
                    //weapon list in json?
                    //Check racial weapons: primary as two-handed or different?
                    //maybe add primary variants for nat weapons and change species list accordingly
                    //id numbers and druid and monk bool for each weapon, in addition to the weapon structure?

                loop {
                           //Just check how to code this later, it will probably be different
                             let mut name = weapon.name;

                                if name.to_lowercase() == "done" {
                                    if weapons.is_empty() == true {
                                    let name = "None".to_string();
                                    let attack_bonus = 0;
                                    let damage = "-".to_string() ;
                                    let critical = "-".to_string();
                                    let dtype = "-".to_string();
                                    let range = "-".to_string();
                                    let category = "melee".to_string();
                                    let notes = "-".to_string();
                                    let weapon = Weapon {
                                            name,
                                            attack_bonus,
                                            damage,
                                            critical,
                                            dtype,
                                            range,
                                            category,
                                            notes,
                                        };
                                        weapons.push(weapon);
                                    }
                                    break;
                                }

                                let attack_bonus = read_i32("Enter attack bonus:");
                                let damage = read_string("Enter damage (example: 1d8+3):");
                                let critical = read_string("Enter critical (example: 19-20/x2):");
                                let dtype = read_string("Enter damage type: ");
                                let range = read_string("Enter range:");
                                let category = read_string("Enter category as 'melee', 'bow', 'thrown', 'ranged', or 'two handed'.  It will default to melee if invalid."); 
                                let notes = read_string("Enter notes:");

                                // This builds one Weapon object.
                                let weapon = Weapon {
                                    name,
                                            attack_bonus,
                                            damage,
                                            critical,
                                            dtype,
                                            range,
                                            category,
                                            notes,
                                };

                        // Add the weapon into the vector list.
                        weapons.push(weapon);
                    }

                //Base attack Bonus:
                 let mut a_bab: i32 = species.bab;
                 for c in classes {
                     a_bab = a_bab + c.bab;
                 };
                 //Does size attack modifier add to bab or attack total only?

                //Equipment: 
                //Check a_total_gold, a_level, and class, 
                //assign equipment until a_total_gold is either less than cost or less than a suggested remainder
                let mut mount_bool = false;

                //If a mount is purchased, mount_bool == true
                let mut a_equipment : Vec<String> = Vec::new();
                    loop {
                                println!("Please enter any equipment and any desired information about it.  If finished, type 'done'.");
                                 let mut stuff = String::new();
                                    io::stdin().read_line(&mut stuff).unwrap();
                                    let stuff = stuff.trim().to_string();

                                    if stuff.to_lowercase() == "done" {
                                        break;
                                    }
                                       a_equipment.push(stuff);
                    };

                //Saves: 
                //Base save: species.save_bonus + iterate through class save bonuses
                //Magic modifiers: check classes, check equipment
                let mut base_saves:Vec<i32> = Vec::new();
                let mut save_magic: Vec<i32> = Vec::new();
                let mut save_misc: Vec<i32> = Vec::new();

                let fort = read_i32("Enter base fortitude save: ");
                base_saves.push(fort);
                let reflex = read_i32("Enter base reflex save: ");
                base_saves.push(reflex);
                let will = read_i32("Enter base will save: ");
                base_saves.push(will);

                let fmag = read_i32("Enter magic modifiers for fortitude save: ");
                save_magic.push(fmag);
                let rmag = read_i32("Enter magic modifiers for reflex save: ");
                save_magic.push(rmag);
                let wmag = read_i32("Enter magic modifiers for will save: ");
                save_magic.push(wmag);

                let fmisc = read_i32("Enter miscellaneous modifiers to fortitude save: ");
                save_misc.push(fmisc);
                let rmisc = read_i32("Enter miscellaneous modifiers to reflex save: ");
                save_misc.push(fort);
                let wmisc = read_i32("Enter miscellaneous modifiers to will save: ");
                save_misc.push(wmisc);

                let mut save_total: Vec<i32> = Vec::new();
                save_total.push(base_saves[0] + con_mod + save_magic[0] + save_misc[0]);
                save_total.push(base_saves[1] + dex_mod + save_magic[1] + save_misc[1]);
                save_total.push(base_saves[2] + wis_mod + save_magic[2] + save_misc[2]);

                //Skills: 
                //Remember humans get +4 at 1st and +1 per level after
                let mut skill_points = 0;
                //Skill points: bab_skill_feat 1 * 2, + class skill calcs iterated, + Human Skill calc
                //human_skill bool
                //IN CLASS: detect order of an "array", str, dex, con, etc. and do that set of skills first?
                //IN CLASS: priority skills?  Random from a few sets?
                //IN CLASS: assign 3+a_level ranks in order and subtract from skill_points until 0
                //Calc Skill Synergy!!!!!!!  If (key), (ranks) > 5 => (key), (misc +2)
                //IN CLASS: class skills vec, match to each skill enum?  Do we need this?
                //Match species skill bonus key, add each value to misc of the relevant key
                 #[derive(Hash, Eq, PartialEq, Debug)]
                struct Skill {
                    name: String,
                    ranks: i32,
                    ability: i32,
                    misc_mod: i32,
                }
                
                let str_skills = vec! {
                    "Climb",
                    "Jump",
                    "Swim"
                };

                let dex_skills = vec! {
                    "Balance",
                    "Escape Artist",
                    "Hide",
                    "Move Silently",
                    "Open Lock",
                    "Ride",
                    "Sleight of Hand",
                    "Tumble",
                    "Use Rope",
                };

                let int_skills  = vec! {
                    "Appraise",
                    "Decipher Script",
                    "Disable Device",
                    "Forgery",
                    "Search",
                    "Spellcraft",
                };
                let wis_skills = vec! {
                    "Heal",
                    "Listen",
                    "Sense Motive",
                    "Spot",
                    "Survival",
                };
                let cha_skills = vec! {
                    "Bluff",
                    "Diplomacy",
                    "Disguise",
                    "Gather Information",
                    "Handle Animal",
                    "Intimidate",
                    "Use Magic Device",
                };
                let mut craft_skills: Vec<String> = Vec::new();
                let mut know_skills: Vec<String> = Vec::new();
                let mut prof_skills: Vec<String> = Vec::new();
                let mut perf_skills: Vec<String> = Vec::new();

                let mut a_skills: Vec<Skill> = Vec::new();

                println!("Please enter the ranks and any miscellaneous modifier for each skill.  If you don't have ranks in a skill, type '0'.");

                let conname = "Concentration".to_string();
                let conrank = read_i32("Enter Concentration skill ranks: ");
                let conmisc = read_i32("Enter Concentration skill miscellaneous modifier: ");
                let con_skill = Skill {
                    name : conname,
                    ranks : conrank,
                    ability : a_con_mod,
                    misc_mod : conmisc,
                };

                a_skills.push(con_skill);

                //Strength skills
                for sstr in str_skills.iter() {

                    let name = sstr.to_string();

                    println!("Ranks for {}:", sstr);

                    let ranks: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,   // break with value, NOT return
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    println!("Miscellaneous modifier for {}:", sstr);

                    let misc_mod: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    let ability = a_str_mod;

                    let skill = Skill {
                        name,
                        ranks,
                        ability,
                        misc_mod,
                    };

                    a_skills.push(skill);
                }

                //Dex skills
                for sdex in dex_skills.iter() {

                    let name = sdex.to_string();

                    println!("Ranks for {}:", sdex);

                    let ranks: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,   // break with value, NOT return
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    println!("Miscellaneous modifier for {}:", sdex);

                    let misc_mod: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    let ability = a_dex_mod;

                    let skill = Skill {
                        name,
                        ranks,
                        ability,
                        misc_mod,
                    };

                    a_skills.push(skill);
                }

                //Intelligence skills
                for sint in int_skills.iter() {

                    let name = sint.to_string();

                    println!("Ranks for {}:", sint);

                    let ranks: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,   // break with value, NOT return
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    println!("Miscellaneous modifier for {}:", sint);

                    let misc_mod: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    let ability = a_int_mod;

                    let skill = Skill {
                        name,
                        ranks,
                        ability,
                        misc_mod,
                    };

                    a_skills.push(skill);
                }

                //Wisdom skills
                for swis in wis_skills.iter() {

                    let name = swis.to_string();

                    println!("Ranks for {}:", swis);

                    let ranks: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,   // break with value, NOT return
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    println!("Miscellaneous modifier for {}:", swis);

                    let misc_mod: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    let ability = a_wis_mod;

                    let skill = Skill {
                        name,
                        ranks,
                        ability,
                        misc_mod,
                    };

                    a_skills.push(skill);
                }

                //Charisma skills
                for scha in cha_skills.iter() {

                    let name = scha.to_string();

                    println!("Ranks for {}:", scha);

                    let ranks: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,   // break with value, NOT return
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    println!("Miscellaneous modifier for {}:", scha);

                    let misc_mod: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    let ability = a_cha_mod;

                    let skill = Skill {
                        name,
                        ranks,
                        ability,
                        misc_mod,
                    };

                    a_skills.push(skill);
                }

                //Craft skills
                    loop {
                                println!("Please enter the name of the craft skill, such as 'woodworking.'  If finished, type 'done'.");
                                 let mut key = String::new();
                                    io::stdin().read_line(&mut key).unwrap();
                                    let key = key.trim().to_string();

                                    if key.to_lowercase() == "done" {
                                        break;
                                    }
                                       let craft_name = format! ("Craft: ({})", key);
                                       let name = craft_name;

                                       craft_skills.push(name);
                    }

                for scraft in craft_skills.iter() {

                    let name = scraft.to_string();

                    println!("Ranks for {}:", scraft);

                    let ranks: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,   // break with value, NOT return
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    println!("Miscellaneous modifier for {}:", scraft);

                    let misc_mod: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    let ability = a_int_mod;

                    let skill = Skill {
                        name,
                        ranks,
                        ability,
                        misc_mod,
                    };

                    a_skills.push(skill);
                }

                //Knowledge skills
                    loop {
                                println!("Please enter the name of the Knowledge skill, such as 'arcana.'  If finished, type 'done'.");
                                 let mut key = String::new();
                                    io::stdin().read_line(&mut key).unwrap();
                                    let key = key.trim().to_string();

                                    if key.to_lowercase() == "done" {
                                        break;
                                    }
                                       let know_name = format! ("Knowledge: ({})", key);
                                       let name = know_name;

                                       know_skills.push(name);
                    }

                for sknow in know_skills.iter() {

                    let name = sknow.to_string();

                    println!("Ranks for {}:", sknow);

                    let ranks: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,   // break with value, NOT return
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    println!("Miscellaneous modifier for {}:", sknow);

                    let misc_mod: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    let ability = a_int_mod;

                    let skill = Skill {
                        name,
                        ranks,
                        ability,
                        misc_mod,
                    };

                    a_skills.push(skill);
                }

                //Profession skills
                    loop {
                                println!("Please enter the name of the profession skill, such as 'sailor.'  If finished, type 'done'.");
                                 let mut key = String::new();
                                    io::stdin().read_line(&mut key).unwrap();
                                    let key = key.trim().to_string();

                                    if key.to_lowercase() == "done" {
                                        break;
                                    }
                                       let prof_name = format! ("Profession: ({})", key);
                                       let name = prof_name;

                                       prof_skills.push(name);
                    }

                for sprof in prof_skills.iter() {

                    let name = sprof.to_string();

                    println!("Ranks for {}:", sprof);

                    let ranks: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,   // break with value, NOT return
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    println!("Miscellaneous modifier for {}:", sprof);

                    let misc_mod: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    let ability = a_wis_mod;

                    let skill = Skill {
                        name,
                        ranks,
                        ability,
                        misc_mod,
                    };

                    a_skills.push(skill);
                }

                //Perform skills
                    loop {
                                println!("Please enter the name of the perform skill, such as 'wind instrument.'  If finished, type 'done'.");
                                 let mut key = String::new();
                                    io::stdin().read_line(&mut key).unwrap();
                                    let key = key.trim().to_string();

                                    if key.to_lowercase() == "done" {
                                        break;
                                    }
                                       let perf_name = format! ("Perform: ({})", key);
                                       let name = perf_name;

                                       perf_skills.push(name);
                    }

                for sperf in perf_skills.iter() {

                    let name = sperf.to_string();

                    println!("Ranks for {}:", sperf);

                    let ranks: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,   // break with value, NOT return
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };

                    println!("Miscellaneous modifier for {}:", sperf);

                    let misc_mod: i32 = loop {
                        let mut input = String::new();
                        io::stdin().read_line(&mut input).unwrap();

                        match input.trim().parse::<i32>() {
                            Ok(val) => break val,
                            Err(_) => println!("Invalid number, try again."),
                        }
                    };
                    let misc_mod = a_cha_mod;
                    let skill = Skill {
                        name,
                        ranks,
                        ability,
                        misc_mod,
                    };

                    a_skills.push(skill);
                }

                     //Description: 
                     //Need to populate stats first
                    let mut a_description = String::new();
                    //Pull a random description from description in Species AND
                    //push an added string based on Str value, for example "An exceptionally muscular "


                    //MOVE SIZE BELOW ATTACK, the variables it needs are not yet created
                   //Size: 

                      let (
                        size_attack_mod,
                        size_ac_mod,
                        size_grapple_mod,
                        space_ft,
                        reach_ft,
                        speed_mod,
                    ) = match chosen_species.size {
                        Size::Fine        => ( 8,  8, -16,  1,  0,   0),
                        Size::Diminutive  => ( 4,  4, -12,  1,  0,   0),
                        Size::Tiny        => ( 2,  2,  -8,  2,  0,   0),
                        Size::Small       => ( 1,  1,  -4,  5,  5,   0),
                        Size::Medium      => ( 0,  0,   0,  5,  5,   0),
                        Size::Large       => (-1, -1,   4, 10, 10, -10),
                        Size::Huge        => (-2, -2,   8, 15, 15, -20),
                        Size::Gargantuan  => (-4, -4,  12, 20, 20, -30),
                        Size::Colossal    => (-8, -8,  16, 30, 30, -40),
                    };

                    //Add modifier to attack.
                    //add to where?

                    //calculate AC values
                    a_ac = 10 + a_armor[0] + a_shield[0] + a_acdex + size_ac_mod + a_nat + a_deflect + a_misc ;
                    let mut a_touch_ac = 10 + a_acdex + size_ac_mod + a_deflect ;
                    let mut a_ff_ac =  10 + a_armor[0] + a_shield[0] + size_ac_mod + a_nat + a_deflect + a_misc ;

                    //Grapple: 
                    let misc_grapple = species.grapple_bonus;
                    let mut grapple = bab + str_mod + size_grapple_mod + misc_grapple;

                    //Magic section: 
                    //IN CLASS: basically all of this as bool, if yes...
                    //...detail each item, calc automatically
                    //IN SPECIES: 

                    let mut a_magicchoice = false; //false if class name is not (magic classes) && species.magic_bool == false
                    //IN CLASS: specialty_bool, prohibited_bool, spells_bool, rage_bool, turn_bool, domain_bool
                    let mut domain1n = String::new();
                    let mut domain1d = String :: new();
                    let mut domain2n = String::new();
                    let mut domain2d = String ::new();
                    let mut specialty = String::new();
                    let mut prohibited = String::new();
                    let mut sfc: i32 = 0;
                 #[derive(Hash, Eq, PartialEq, Clone, Debug)]
                struct Spell_lvl {
                    known: i32,
                    dc: i32,
                    pd: i32,
                    bonus: i32,
                    lspells: Vec<String>
                }

                let mut spells: Vec<Spell_lvl> = Vec::new();
                let spell_levels = vec! {
                    "Cantrips",
                    "First Level Spells",
                    "Second Level Spells",
                    "Third Level Spells",
                    "Fourth Level Spells",
                    "Fifth Level Spells",
                    "Sixth Level Spells",
                    "Seventh Level Spells",
                    "Eighth Level Spells",
                    "Ninth Level Spells",
                    "Tenth Level Spells",
                    "This program does not accept spells beyond tenth level, please type 'done'"
                };
                let mut rage: Vec<i32> = Vec::new();
                rage = vec!{0,0,0,0,0};
                //collects misc additions to turns per day, turning check, turning damage, and collects relevant class level
                let mut turn: Vec<i32> = Vec::new();
                let mut turnpd: i32 = 0;
                let mut turncmod: i32 = 0;
                let mut turndam: i32 = 0;

                println!("Does your character have any type of spells, rage, turn/rebuke, or access to domains?");
                io::stdin()
                        .read_line(&mut ui_magicchoice)
                        .expect("Failed to read magic choice");
                        if ui_magicchoice.trim().to_lowercase().as_str().contains("yes") {
                            println!("Does your character have access to cleric domains?");
                            io::stdin()
                                .read_line(&mut ui_domainchoice)
                                .expect("Failed to read domain choice");
                            if ui_domainchoice.trim().to_lowercase().as_str().contains("yes") {
                            domain1n = read_string("Please enter the first domain name: ");
                            domain1d = read_string("Please enter the first domain power: ");
                            domain2n = read_string("Please enter the second domain name: ");
                            domain2d = read_string("Please enter the second domain power: ");
                            };
                            println!("Does your character have access to a wizard specialty?");
                            io::stdin()
                                .read_line(&mut ui_specialtychoice)
                                .expect("Failed to read specialty choice");
                            if ui_specialtychoice.trim().to_lowercase().as_str().contains("yes") {
                            specialty = read_string("Please enter specialty: ");
                            };
                            println!("Does your character have a forbidden school of magic?");
                            io::stdin()
                                .read_line(&mut ui_prohibitedchoice)
                                .expect("Failed to read prohibited choice");
                            if ui_prohibitedchoice.trim().to_lowercase().as_str().contains("yes") {
                                prohibited = read_string("Please enter prohibited school: ");
                            };
                            sfc = read_i32("Please enter spell failure chance as a whole number without the percent sign:");
                            //Spells are listed and spell level details are collected:
                            println!("Does your character have access to spells?");
                            io::stdin()
                                .read_line(&mut ui_spellchoice)
                                .expect("Failed to read spell choice");
                                if ui_spellchoice.trim().to_lowercase().as_str().contains("yes") {
                                    println!("For each spell level, enter spells known, save DC, spells per-day, and any bonus spells when asked:");
                                    for levels in &spell_levels {
                                        println!("Do you have any {}?  When finished, type 'done'.", levels);
                                                         let mut lvlchoice = String::new();
                                                            io::stdin().read_line(&mut lvlchoice).unwrap();
                                                            let lvlchoice = lvlchoice.trim().to_string();

                                                            if lvlchoice.to_lowercase() == "done" {
                                                                break;
                                                            };

                                                            if lvlchoice.to_lowercase() == "yes" {
                                                                let known = read_i32("Enter number known: ");
                                                                let dc = read_i32("Enter save DC: ");
                                                                let pd = read_i32("Enter number per day: ");
                                                                let bonus = read_i32("Enter the number of bonus spells: ");
                                                                let mut lspell: Vec<String> = Vec::new();
                                                                loop {
                                                                        println!("Please enter each spell you know at this level.  If you don't know any, type 'None' and when finished, type 'done'.");
                                                                           let mut spellk = String::new();
                                                                           io::stdin().read_line(&mut spellk).unwrap();
                                                                           let spellk = spellk.trim().to_string();

                                                                            if spellk.to_lowercase() == "done" {
                                                                                break;
                                                                            }
                                                                lspell.push(spellk);
                                                                };

                                                                // This builds one Spells object.
                                                                let spell_lvl = Spell_lvl {
                                                                            known,
                                                                            dc,
                                                                            pd,
                                                                            bonus,
                                                                            lspells: lspell,
                                                                };

                                                            // Add the spell level info into the vector list.
                                                            spells.push(spell_lvl);
                                                            };
                                                };
                                };
                            println!("Does your character have access to rage?");
                            io::stdin()
                                .read_line(&mut ui_ragechoice)
                                .expect("Failed to read rage choice");
                            if ui_ragechoice.trim().to_lowercase().as_str().contains("yes") {
                            let ragepd = read_i32("Please enter rages per day: ");
                            let ragedur =  read_i32("Please enter rage duration: ");
                            let ragestr =  read_i32("Please enter rage strength/constitution bonus: ");
                            let ragewill =  read_i32("Please enter rage bonus to Will saves: ");
                            let rageac =  read_i32("Please enter rage AC penalty: ");
                            rage = vec![ragepd, ragedur,ragestr,ragewill,rageac];
                            };
                            println!("Does your character have access to turn/rebuke undead?");
                            io::stdin()
                                .read_line(&mut ui_turnchoice)
                                .expect("Failed to read turn/rebuke choice");
                            if ui_turnchoice.trim().to_lowercase().as_str().contains("yes") {
                            let turn1 = read_i32("Please enter any bonus turning attempts per day: "); 
                            let turn2 = read_i32("Please enter any miscellaneous turning check bonus: "); 
                            let turn3 = read_i32("Please enter any miscellaneous bonus to turning damage: "); 
                            let turn4 = read_i32("Please enter relevant level for turn/rebuke: "); 
                            turn = vec![turn1, turn2, turn3, turn4];
                            turnpd = 3 + cha_mod + turn[0];
                            turncmod = cha_mod + turn[1];
                            turndam = turn[3] + cha_mod + turn[2];
                            };
                        };

                //Animal companion, familiar, or cohort:
                //IN CLASS: companion_bool, companion_type [none, companion, familiar, or cohort]
                //IN EQUIPMENT: mount_bool = true, companion_type [mount]
                let mut loopcounter = 0;
                for c in classes {
                    if companion_bool == true {
                    loopcounter += 1;
                    };
                };
                if mount_bool == true {
                    loopcounter += 1;
                    //Add mount in this if or in another?
                    //Mount species needs to check with Size
                    //Don't check for humanoud bool, or do?
                };
                //Use companion type to determine what to populate
                 #[derive(Hash, Eq, PartialEq, Debug)]
                struct Companion {
                    cname: String,
                    ctype: String,
                    cstr: i32,
                    cdex: i32,
                    ccon: i32,
                    cint: i32,
                    cwis: i32,
                    ccha: i32,
                    cinit: i32,
                    cspeed: String,
                    csize: i32,
                    cnat: i32,
                    cacmisc: i32,
                    cac: i32,
                    ctouch: i32,
                    cff: i32,
                    chp: i32,
                    cgrapple: i32,
                    cfort: i32,
                    cref: i32,
                    cwill: i32,
                    cweapons: Vec<Weapon>,
                    cskills: Vec<Skill>,
                    cfeats: Vec<String>,
                    ctricks: String,
                    cdesc: String,
                    clspells: Vec<Spell_lvl>
                }
                let mut companions: Vec<Companion> = Vec::new();
                const LEVEL_NAMES: [&str; 12] = [
                    "Cantrips",
                    "First Level",
                    "Second Level",
                    "Third Level",
                    "Fourth Level",
                    "Fifth Level",
                    "Sixth Level",
                    "Seventh Level",
                    "Eighth Level",
                    "Ninth Level",
                    "Tenth Level",
                    "This program does not support spells beyond tenth level, please type 'done'"
                ];
                let mut cui_magicchoice = String::new();
                let mut cui_specialtychoice = String::new();
                let mut cui_prohibitedchoice = String::new();
                let mut cui_spellchoice = String::new();
                let mut cui_ragechoice = String::new();
                let mut cui_turnchoice = String::new();
                let mut cui_domainchoice = String::new();
                let mut cdomain1n = String::new();
                let mut cdomain1d = String :: new();
                let mut cdomain2n = String::new();
                let mut cdomain2d = String ::new();
                let mut cspecialty = String::new();
                let mut cprohibited = String::new();
                let mut csfc: i32 = 0;
                let mut crage: Vec<i32> = Vec::new();
                crage = vec!{0,0,0,0,0};
                //collects misc additions to turns per day, turning check, turning damage, and collects relevant class level
                let mut cturn: Vec<i32> = Vec::new();
                let mut cturnpd: i32 = 0;
                let mut cturncmod: i32 = 0;
                let mut cturndam: i32 = 0;

                ui_companionchoice = read_string("Does your character have a familiar, animal companion, or any cohorts?");
                    if ui_companionchoice.trim().to_lowercase().as_str().contains("yes") {
                    let mut companion_amount = read_i32("How many familiars, companions, or cohorts do you have?");
                    loop {
                        if loopcounter >= companion_amount {
                            break;
                        };
                        loopcounter += 1;
                        let cname = read_string("Please enter the creature's name: ");
                        let ctype = read_string("Please enter if this is a familar, animal companion, or cohort, and the species: ");
                        let mut cstr: i32 = 0;
                        let mut cdex: i32 = 0;
                        let mut ccon: i32 = 0;
                        let mut cint: i32 = 0;
                        let mut cwis: i32 = 0;
                        let mut ccha: i32 = 0;
                        let cstatchoice = read_string("Would you like to roll companion stats?  They will generate automatically otherwise.  If you do not know the racial modifiers, entering the stats is recommended.");
                        if cstatchoice.trim().to_lowercase().as_str().contains("yes") {
                        cstr = read_i32("Please enter strength:");
                        cdex = read_i32("Please enter constitution:");
                        ccon = read_i32("Please enter dexterity:");
                        cint = read_i32("Please enter intelligence:");
                        cwis = read_i32("Please enter wisdom:");
                        ccha = read_i32("Please enter charisma:");
                        } else {
                        cstr = roll_4d6();
                        cdex = roll_4d6();
                        ccon = roll_4d6();
                        cint = roll_4d6();
                        cwis = roll_4d6();
                        ccha = roll_4d6();
                        let cstrplus = read_i32("Please enter any adjustments to strength:");
                        let cdexplus = read_i32("Please enter any adjustments to dexterity:");
                        let cconplus = read_i32("Please enter any adjustments to constitution:");
                        let cintplus = read_i32("Please enter any adjustments to intelligence:");
                        let cwisplus = read_i32("Please enter any adjustments to wisdom:");
                        let cchaplus = read_i32("Please enter any adjustments to charisma:");
                        cstr = cstr + cstrplus;
                        cdex = cdex + cdexplus;
                        ccon = ccon + cconplus;
                        cint = cint + cintplus;
                        cwis = cwis + cwisplus;
                        ccha = ccha + cchaplus;
                        };

                        let cinitplus = read_i32("Enter any modifier to the creature's initiative: ");
                        let cinit = cinitplus + ((cdex-10)/2);
                        let cspeed = read_string("Please enter total speed in any format desired (You can note othe rmodes of movement in parenthesis.)");
                        let cdex_mod: i32 = (cdex -10)/2 ;
                        let csizechoice = read_string("Please enter the first letter of companion size: ");
                        let csize: i32 = match csizechoice.trim().to_uppercase().as_str() {
                                "F" => 8,
                                "D" => 4,
                                "T" => 2,
                                "S" => 1,
                                "M" => 0,
                                "L" => -1,
                                "H" => -2,
                                "G" => -4,
                                "C" => -8,
                                "N" => 0,
                                _ => 0
                        };
                        let cnat = read_i32("Enter companion natural armor: ");
                        let cacmisc = read_i32("Enter any misc modifier for companion AC: ");
                        let cac = 10 + cdex_mod + csize + cnat + cacmisc;
                        let ctouch = 10 + cdex_mod + csize + cacmisc;
                        let cff = 10 + csize + cnat + cacmisc;
                        let mut chp: i32 = 0;
                        let mut chp_base = 0;
                        let chp_conmod = (ccon - 10)/2;
                        let mut chp_conadd = 0;
                        let chpchoice = read_string("Do you want to roll HP for your companion?");
                        if chpchoice.trim().to_lowercase().as_str().contains("yes") {
                            chp = read_i32("Enter rolled HP with con modifier added per Hit Die: ");
                        } else {
                            let chdnum = read_i32("Please enter the TOTAL number of Hit Dice the creature has: ");
                            println!("How many of each die to roll:");
                            let chd_amounts = vec![
                                read_stat("d4"),   // prints "d4:"
                                read_stat("d6"),
                                read_stat("d8"),
                                read_stat("d10"),
                                read_stat("d12"),
                            ];
                            println!("Rolling HP automatically...");
                            chp_conadd = chp_conmod * chdnum;
                            let d4_amount: i32 = *chd_amounts.get(0).expect("Stats vector is empty"); 
                           let d6_amount: i32 = *chd_amounts.get(1).expect("Stats vector is empty"); 
                           let d8_amount: i32 = *chd_amounts.get(2).expect("Stats vector is empty"); 
                           let d10_amount: i32 = *chd_amounts.get(3).expect("Stats vector is empty"); 
                           let d12_amount: i32 = *chd_amounts.get(4).expect("Stats vector is empty"); 

                            for _ in 0..d4_amount {
                                chp_base += roll_1d4();
                            }
                            for _ in 0..d6_amount {
                                chp_base += roll_1d6();
                            }
                            for _ in 0..d8_amount {
                                chp_base += roll_1d8();
                            }
                            for _ in 0..d10_amount {
                                chp_base += roll_1d10();
                            }
                            for _ in 0..d12_amount {
                                chp_base += roll_1d12();
                            }
                           chp = chp_conadd + chp_base;
                        };

                        let cgrapple = ((cstr - 10) /2) + read_i32("Enter any miscellaneous or size modifiers to grapple: ");
                        let cfort = read_i32("Please enter base fortitude save and any additional modifiers as an integer: ");
                        let cref  = read_i32("Please enter base reflex save and any additional modifiers as an integer: ");
                        let cwill = read_i32("Please enter base will save and any additional modifiers as an integer: ");
                        let mut clspells: Vec<Spell_lvl> = Vec::new();
                        //Attacks and weapons: 
                                                let mut cweapons: Vec<Weapon> = Vec::new();

                                                loop {
                                                            println!("Please enter the name of each weapon.  If finished, type 'done'.");
                                                             let mut name = String::new();
                                                                io::stdin().read_line(&mut name).unwrap();
                                                                let name = name.trim().to_string();

                                                                if name.to_lowercase() == "done" {
                                                                    if weapons.is_empty() == true {
                                                                    let name = "None".to_string();
                                                                    let attack_bonus = 0;
                                                                    let damage = "-".to_string() ;
                                                                    let critical = "-".to_string();
                                                                    let dtype = "-".to_string();
                                                                    let range = "-".to_string();
                                                                    let category = "melee".to_string();
                                                                    let notes = "-".to_string();
                                                                    let weapon = Weapon {
                                                                            name,
                                                                            attack_bonus,
                                                                            damage,
                                                                            critical,
                                                                            dtype,
                                                                            range,
                                                                            category,
                                                                            notes,
                                                                        };
                                                                        cweapons.push(weapon);
                                                                    }
                                                                    break;
                                                                }

                                                                let attack_bonus = read_i32("Enter attack bonus:");
                                                                let damage = read_string("Enter damage (example: 1d8+3):");
                                                                let critical = read_string("Enter critical (example: 19-20/x2):");
                                                                let dtype = read_string("Enter damage type: ");
                                                                let range = read_string("Enter range:");
                                                                let category = read_string("Enter category as 'melee', 'bow', 'thrown', 'ranged', or 'two handed'.  It will default to melee if invalid."); 
                                                                let notes = read_string("Enter notes:");

                                                                // This builds one Weapon object.
                                                                let cweapon = Weapon {
                                                                    name,
                                                                            attack_bonus,
                                                                            damage,
                                                                            critical,
                                                                            dtype,
                                                                            range,
                                                                            category,
                                                                            notes,
                                                                };

                                                        // Add the weapon into the vector list.
                                                        cweapons.push(cweapon);
                                                    }

                                                    if cweapons.is_empty() == true {

                                                    let name = "None".to_string();
                                                    let attack_bonus = 0;
                                                    let damage = "-".to_string();
                                                    let critical = "-".to_string();
                                                    let dtype = "-".to_string();
                                                    let range = "-".to_string();
                                                    let category = "melee".to_string();
                                                    let notes = "-".to_string();

                                                    let weapon = Weapon {
                                                    name,
                                                    attack_bonus,
                                                    damage,
                                                    critical,
                                                    dtype,
                                                    range,
                                                    category,
                                                    notes,
                                                    };

                                                    cweapons.push(weapon);
                                                    };

                            //Skills for companions: 
                            let mut ccraft_skills: Vec<String> = Vec::new();
                            let mut cknow_skills: Vec<String> = Vec::new();
                            let mut cprof_skills: Vec<String> = Vec::new();
                            let mut cperf_skills: Vec<String> = Vec::new();

                            let mut cskills: Vec<Skill> = Vec::new();

                            println!("Please enter the ranks and any miscellaneous modifier for each skill.  If it doesn't have ranks in a skill, type '0'.");

                            let comconskillname = "Concentration".to_string();
                            let cconrank = read_i32("Enter Concentration skill ranks: ");
                            let cconmisc = read_i32("Enter Concentration skill miscellaneous modifier: ");
                            let ccon_mod = (ccon-10)/2;
                            let ccon_skill = Skill {
                                name : comconskillname,
                                ranks : cconrank,
                                ability : ccon_mod,
                                misc_mod : cconmisc,
                            };

                            cskills.push(ccon_skill);

                            //Strength skills
                            for sstr in str_skills.iter() {

                                let name = sstr.to_string();

                                println!("Ranks for {}:", sstr);

                                let ranks: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,   // break with value, NOT return
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                println!("Miscellaneous modifier for {}:", sstr);

                                let misc_mod: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                let ability = (cstr - 10)/2;

                                let cskill = Skill {
                                    name,
                                    ranks,
                                    ability,
                                    misc_mod,
                                };

                                cskills.push(cskill);
                            }

                            //Dex skills
                            for sdex in dex_skills.iter() {

                                let name = sdex.to_string();

                                println!("Ranks for {}:", sdex);

                                let ranks: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,   // break with value, NOT return
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                println!("Miscellaneous modifier for {}:", sdex);

                                let misc_mod: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                let ability = (cdex - 10)/2;

                                let cskill = Skill {
                                    name,
                                    ranks,
                                    ability,
                                    misc_mod,
                                };

                                cskills.push(cskill);
                            }

                            //Intelligence skills
                            for sint in int_skills.iter() {

                                let name = sint.to_string();

                                println!("Ranks for {}:", sint);

                                let ranks: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,   // break with value, NOT return
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                println!("Miscellaneous modifier for {}:", sint);

                                let misc_mod: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                let ability = (cint - 10)/2;

                                let cskill = Skill {
                                    name,
                                    ranks,
                                    ability,
                                    misc_mod,
                                };

                                cskills.push(cskill);
                            }

                            //Wisdom skills
                            for swis in wis_skills.iter() {

                                let name = swis.to_string();

                                println!("Ranks for {}:", swis);

                                let ranks: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,   // break with value, NOT return
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                println!("Miscellaneous modifier for {}:", swis);

                                let misc_mod: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                let ability = (cwis - 10)/2;

                                let cskill = Skill {
                                    name,
                                    ranks,
                                    ability,
                                    misc_mod,
                                };

                                cskills.push(cskill);
                            }

                            //Charisma skills
                            for scha in cha_skills.iter() {

                                let name = scha.to_string();

                                println!("Ranks for {}:", scha);

                                let ranks: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,   // break with value, NOT return
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                println!("Miscellaneous modifier for {}:", scha);

                                let misc_mod: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                let ability = (ccha - 10)/2;

                                let cskill = Skill {
                                    name,
                                    ranks,
                                    ability,
                                    misc_mod,
                                };

                                cskills.push(cskill);
                            }

                            //Craft skills
                                loop {
                                            println!("Please enter the name of the craft skill, such as 'woodworking.'  If finished, type 'done'.");
                                             let mut key = String::new();
                                                io::stdin().read_line(&mut key).unwrap();
                                                let key = key.trim().to_string();

                                                if key.to_lowercase() == "done" {
                                                    break;
                                                }
                                                   let craft_name = format! ("Craft: ({})", key);
                                                   let name = craft_name;

                                                   ccraft_skills.push(name);
                                }

                            for scraft in ccraft_skills.iter() {

                                let name = scraft.to_string();

                                println!("Ranks for {}:", scraft);

                                let ranks: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,   // break with value, NOT return
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                println!("Miscellaneous modifier for {}:", scraft);

                                let misc_mod: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                let ability = (cint - 10)/2;

                                let cskill = Skill {
                                    name,
                                    ranks,
                                    ability,
                                    misc_mod,
                                };

                                cskills.push(cskill);
                            }

                            //Knowledge skills
                                loop {
                                            println!("Please enter the name of the Knowledge skill, such as 'arcana.'  If finished, type 'done'.");
                                             let mut key = String::new();
                                                io::stdin().read_line(&mut key).unwrap();
                                                let key = key.trim().to_string();

                                                if key.to_lowercase() == "done" {
                                                    break;
                                                }
                                                   let know_name = format! ("Knowledge: ({})", key);
                                                   let name = know_name;

                                                   cknow_skills.push(name);
                                }

                            for sknow in cknow_skills.iter() {

                                let name = sknow.to_string();

                                println!("Ranks for {}:", sknow);

                                let ranks: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,   // break with value, NOT return
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                println!("Miscellaneous modifier for {}:", sknow);

                                let misc_mod: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                let ability = (cint - 10)/2;

                                let cskill = Skill {
                                    name,
                                    ranks,
                                    ability,
                                    misc_mod,
                                };

                                cskills.push(cskill);
                            }

                            //Profession skills
                                loop {
                                            println!("Please enter the name of the profession skill, such as 'sailor.'  If finished, type 'done'.");
                                             let mut key = String::new();
                                                io::stdin().read_line(&mut key).unwrap();
                                                let key = key.trim().to_string();

                                                if key.to_lowercase() == "done" {
                                                    break;
                                                }
                                                   let prof_name = format! ("Profession: ({})", key);
                                                   let name = prof_name;

                                                   cprof_skills.push(name);
                                }

                            for sprof in cprof_skills.iter() {

                                let name = sprof.to_string();

                                println!("Ranks for {}:", sprof);

                                let ranks: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,   // break with value, NOT return
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                println!("Miscellaneous modifier for {}:", sprof);

                                let misc_mod: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                let ability = (cwis - 10)/2;

                                let cskill = Skill {
                                    name,
                                    ranks,
                                    ability,
                                    misc_mod,
                                };

                                cskills.push(cskill);
                            }


                            //Perform skills
                                loop {
                                            println!("Please enter the name of the perform skill, such as 'wind instrument.'  If finished, type 'done'.");
                                             let mut key = String::new();
                                                io::stdin().read_line(&mut key).unwrap();
                                                let key = key.trim().to_string();

                                                if key.to_lowercase() == "done" {
                                                    break;
                                                }
                                                   let perf_name = format! ("Perform: ({})", key);
                                                   let name = perf_name;

                                                   cperf_skills.push(name);
                                }

                            for sperf in cperf_skills.iter() {

                                let name = sperf.to_string();

                                println!("Ranks for {}:", sperf);

                                let ranks: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,   // break with value, NOT return
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                println!("Miscellaneous modifier for {}:", sperf);

                                let misc_mod: i32 = loop {
                                    let mut input = String::new();
                                    io::stdin().read_line(&mut input).unwrap();

                                    match input.trim().parse::<i32>() {
                                        Ok(val) => break val,
                                        Err(_) => println!("Invalid number, try again."),
                                    }
                                };

                                let ability = (ccha - 10)/2;

                                let cskill = Skill {
                                    name,
                                    ranks,
                                    ability,
                                    misc_mod,
                                };

                                cskills.push(cskill);
                            }

                        let mut cfeats : Vec<String> = Vec::new();
                            loop {
                                println!("Please enter each of the creature's feats, class features, or racial abilities with any desired information about it.  If finished, type 'done'.");
                                 let mut cfeat = String::new();
                                    io::stdin().read_line(&mut cfeat).unwrap();
                                    let cfeat = cfeat.trim().to_string();

                                    if cfeat.to_lowercase() == "done" {
                                        break;
                                    }
                                       cfeats.push(cfeat);
                                };

                        println!("Does your companion have any type of spells, rage, turn/rebuke, or access to domains?");
                        io::stdin()
                                .read_line(&mut cui_magicchoice)
                                .expect("Failed to read magic choice");
                                if cui_magicchoice.trim().to_lowercase().as_str().contains("yes") {
                                    println!("Does your companion have access to cleric domains?");
                                    io::stdin()
                                        .read_line(&mut cui_domainchoice)
                                        .expect("Failed to read domain choice");
                                    if cui_domainchoice.trim().to_lowercase().as_str().contains("yes") {
                                    cdomain1n = read_string("Please enter the first domain name: ");
                                    cdomain1d = read_string("Please enter the first domain power: ");
                                    cdomain2n = read_string("Please enter the second domain name: ");
                                    cdomain2d = read_string("Please enter the second domain power: ");
                                    };
                                    println!("Does your companion have access to a wizard specialty?");
                                    io::stdin()
                                        .read_line(&mut cui_specialtychoice)
                                        .expect("Failed to read specialty choice");
                                    if cui_specialtychoice.trim().to_lowercase().as_str().contains("yes") {
                                    cspecialty = read_string("Please enter specialty: ");
                                    };
                                    println!("Does your companion have a forbidden school of magic?");
                                    io::stdin()
                                        .read_line(&mut cui_prohibitedchoice)
                                        .expect("Failed to read prohibited choice");
                                    if cui_prohibitedchoice.trim().to_lowercase().as_str().contains("yes") {
                                    cprohibited = read_string("Please enter prohibited school: ");
                                    };
                                    sfc = read_i32("Please enter spell failure chance as a whole number without the percent sign:");
                                    //Spells are listed and spell level details are collected:
                                    println!("Does your companion have access to spells?");
                                    io::stdin()
                                        .read_line(&mut cui_spellchoice)
                                        .expect("Failed to read spell choice");
                                                   // Each companion owns its own spell list.
                                                    // --------------------------------------------------

                                                    if cui_spellchoice.trim().to_lowercase().contains("yes") {

                                                        println!("For each spell level, enter spells known, save DC, spells per-day, and any bonus spells:");

                                                        for levels in &LEVEL_NAMES {

                                                            println!("Do you have any {}? Type 'done' when finished.", levels);

                                                            let mut lvlchoice = String::new();
                                                            io::stdin().read_line(&mut lvlchoice).unwrap();
                                                            let lvlchoice = lvlchoice.trim().to_lowercase();

                                                            if lvlchoice == "done" {
                                                                break;
                                                            }

                                                            if lvlchoice == "yes" {

                                                                let known = read_i32("Enter number known: ");
                                                                let dc    = read_i32("Enter save DC: ");
                                                                let pd    = read_i32("Enter number per day: ");
                                                                let bonus = read_i32("Enter bonus spells: ");

                                                                let mut lspells: Vec<String> = Vec::new();

                                                                loop {
                                                                    println!("Enter spell name or 'done':");

                                                                    let mut spellk = String::new();
                                                                    io::stdin().read_line(&mut spellk).unwrap();
                                                                    let spellk = spellk.trim().to_string();

                                                                    if spellk.to_lowercase() == "done" {
                                                                        break;
                                                                    }

                                                                    lspells.push(spellk);
                                                                }

                                                                let spell_lvl = Spell_lvl {
                                                                    known,
                                                                    dc,
                                                                    pd,
                                                                    bonus,
                                                                    lspells,
                                                                };

                                                                clspells.push(spell_lvl);
                                                            }
                                                        }
                                                    }

                                    println!("Does your companion have access to rage?");
                                    io::stdin()
                                        .read_line(&mut ui_ragechoice)
                                        .expect("Failed to read rage choice");
                                    if ui_ragechoice.trim().to_lowercase().as_str().contains("yes") {
                                    let ragepd = read_i32("Please enter rages per day: ");
                                    let ragedur =  read_i32("Please enter rage duration: ");
                                    let ragestr =  read_i32("Please enter rage strength/constitution bonus: ");
                                    let ragewill =  read_i32("Please enter rage bonus to Will saves: ");
                                    let rageac =  read_i32("Please enter rage AC penalty: ");
                                    crage = vec![ragepd, ragedur,ragestr,ragewill,rageac];
                                    };
                                    println!("Does your companion have access to turn/rebuke undead?");
                                    io::stdin()
                                        .read_line(&mut ui_turnchoice)
                                        .expect("Failed to read turn/rebuke choice");
                                    if ui_turnchoice.trim().to_lowercase().as_str().contains("yes") {
                                    let turn1 = read_i32("Please enter any bonus turning attempts per day: "); 
                                    let turn2 = read_i32("Please enter any miscellaneous turning check bonus: "); 
                                    let turn3 = read_i32("Please enter any miscellaneous bonus to turning damage: "); 
                                    let turn4 = read_i32("Please enter relevant level for turn/rebuke: "); 
                                    cturn = vec![turn1, turn2, turn3, turn4];
                                    cturnpd = 3 + cha_mod + cturn[0];
                                    cturncmod = cha_mod + cturn[1];
                                    cturndam = cturn[3] + cha_mod + cturn[2];
                                    };
                                };
                        let ctricks = read_string("Enter any tricks the creature knows: ");
                        let cdesc = read_string("Enter a brief description of the creature: ");

                        let companion = Companion {
                                    cname,
                                    ctype,
                                    cstr,
                                    cdex,
                                    ccon,
                                    cint,
                                    cwis,
                                    ccha,
                                    cinit,
                                    cspeed,
                                    csize,
                                    cnat,
                                    cacmisc,
                                    cac,
                                    ctouch,
                                    cff,
                                    chp,
                                    cgrapple,
                                    cfort,
                                    cref,
                                    cwill,
                                    cweapons,
                                    cskills,
                                    cfeats,
                                    ctricks,
                                    cdesc,
                                    clspells,
                        };
                        companions.push(companion);
                        println!("End of companion section, on to next companion or returning to character.");

                    };
                    };

    //Create complex strings first
    let mut speed_list = String::new();
    if speed_choice.trim().to_lowercase().as_str().contains("yes") {
         for (speed, value) in &speeds {
            speed_list.push_str(&format!("\n{} : {}ft. ", speed, value));
         }
    } else {
            speed_list.push_str(&format!("\nSpeed: {} ft.", final_speed));
    };
    let mut init = String::new();
    if feats.iter().any(|f| f.to_ascii_lowercase().contains("improved init")) {
        init = (dex_mod + 4).to_string();
    } else {
        init = dex_mod.to_string();
    };

    let mut weapons_full_list = String::new();
    for w in weapons.iter() {
     
    let cat = w.category.to_lowercase();

    let mut total = 0;
    if species == "Halfling" && cat.contains("throw") { total += 1};
    total =
        if cat.contains("mel") {
            w.attack_bonus + str_mod + bab
        }
        else if cat.contains("ran") {
            w.attack_bonus + dex_mod + bab
        }
        else if cat.contains("bow") {
            w.attack_bonus + dex_mod + bab
        }
        else if cat.contains("throw") {
            w.attack_bonus + dex_mod + bab
        }
        else if cat.contains("two") {
            w.attack_bonus + str_mod + bab
        }
         else {
            // fallback
            w.attack_bonus + str_mod + bab
        };
        
        let strhalf = str_mod/2;

        let dmgadd =
        if cat.contains("mel") {
            w.attack_bonus + str_mod
        }
        else if cat.contains("ran") {
            w.attack_bonus
        }
        else if cat.contains("bow") {
            w.attack_bonus
        }
        else if cat.contains("throw") {
            w.attack_bonus + str_mod
        }
        else if cat.contains("two") {
            w.attack_bonus + str_mod + strhalf
        }
         else {
            // fallback
            w.attack_bonus
        };

        weapons_full_list.push_str(&format!(
            "{}: +{} ({}) {}+{}  {} {} {}ft. Notes: {}\n",
            w.name,
            total,
            w.attack_bonus,
            w.damage,
            dmgadd,
            w.critical,
            w.dtype,
            w.range,
            w.notes
        ));
    }
    //Attacks:
    let mut bab_print = bab;
    let mut magic_block = String::new();
     if ui_magicchoice.trim().to_lowercase().as_str().contains("yes") {
         if ui_domainchoice.trim().to_lowercase().as_str().contains("yes") {
              magic_block.push_str("Domains:\n");
              magic_block.push_str(&format!("{}: {}\n", domain1n, domain1d));
              magic_block.push_str(&format!("{}: {}\n", domain2n, domain2d));
                    };
         if ui_specialtychoice.trim().to_lowercase().as_str().contains("yes") {
              magic_block.push_str(&format!("Specialty: {}     ", specialty ));
                    };
         if ui_prohibitedchoice.trim().to_lowercase().as_str().contains("yes") {
              magic_block.push_str(&format!("Prohibited School: {}\n", prohibited ));
                    };
         magic_block.push_str(&format!("Spell Failure Chance: {}%", sfc));
         if ui_spellchoice.trim().to_lowercase().as_str().contains("yes") {
              magic_block.push_str("Spells:\n");
                for (lvl, details) in spells.iter().enumerate() {

                        if lvl < LEVEL_NAMES.len() {
                            magic_block.push_str(&format!("{}:\n", LEVEL_NAMES[lvl]));
                        }

                        magic_block.push_str(&format!(
                            " Known:{}  DC:{}  Per Day:{}  Bonus:{}\n",
                            details.known,
                            details.dc,
                            details.pd,
                            details.bonus
                        ));

                        for spell in &details.lspells {
                            magic_block.push_str(&format!("{}, ", spell));
                        }

                        magic_block.push_str(" ");
                }
                magic_block.push_str("\n")
             };
         if ui_ragechoice.trim().to_lowercase().as_str().contains("yes") {
              magic_block.push_str(&format!("Rage: {}/{} per day, Duration: {}, Str/Con Bonus: +{}, Will Bonus: {}, AC Penalty: {}\n", rage[0], rage[0], rage[1], rage[2], rage[3], rage[4] ));
              magic_block.push_str(&format!("Rounds elapsed: 0\n"))
                    };
         if ui_turnchoice.trim().to_lowercase().as_str().contains("yes") {
            match alignment.trim().to_lowercase().as_str() {
                "le" | "ne" | "ce" => magic_block.push_str("Rebuke: "),
                "lg" | "ng" | "cg" => magic_block.push_str("Turn: "),
                _ => magic_block.push_str("Turn/ Rebuke: "),
            };  
            magic_block.push_str(&format!("{}/{} per day, +{} Turning Check, 2d6+{} damage\n", turnpd, turnpd, turncmod, turndam ));
                    };
    };

    //Push to auto_string and format
    auto_string1.push_str("Character Sheet: \n");
    auto_string2.push_str(&format!("Name: {}     Virtue: {}     Vice: {}\nSpecies: {}     Size: {}     Gender: {}", a_name, virtue, vice, chosen_species.name, chosen_species.size, a_gender));
    auto_string3.push_str(&format!("Class: {}  Level: {}  Alignment: {}  Deity: {}\n", a_class, a_level, a_align, a_diety));
    auto_string4.push_str(&format!("Height: {}    Weight: {}\n", a_height, a_weight));
    auto_string5.push_str(&a_title);
    auto_string6.push_str("Backstory: {}\n", a_backstory);
    auto_string7.push_str(&format!("EXP: {}\n", a_exp));
    auto_string8.push_str(&format!("Description: {}\n Age: {} (Birthday: {})\nMotives: {}\nLanguages: {}\n", description, age, birthday, motives, languages));
    auto_string9.push_str(&format!("Minor Notes: \n"));
    auto_string10.push_str("Stats:\n");
    auto_string11.push_str(&format!("STR: {} | {} | INT: {} | {}\nDEX: {} | {} | WIS: {} | {}\nCON: {} | {} | CHA: {} | {}\n", strength, str_mod, intelligence, int_mod, dexterity, dex_mod, wisdom, wis_mod, constitution, con_mod, charisma, cha_mod));
    auto_string12.push_str(&format!("HP: {0} / {}\nAC: {1}", hp, ac));
    auto_string13.push_str(&format!("[AC = 10 + armor: {} + shield: {} + Dex: {} + Size: {} + Nat: {} + Deflection: {} + Misc: {}]", armor[0], shield[0], acdex, size_ac_mod, nat, deflect, misc));
    auto_string13.push_str(&format!("\nTouch: {}     Flat-Footed: {}", touch_ac, ff_ac));
    if ui_armor_choice.trim().to_lowercase().as_str().contains("yes") {
        auto_string13.push_str(&format!("\nArmor worn: {}  Bonus: {} Max Dex: {}  ACP: {}   Weight: {}  ", armor_name, armor[0], armor[1], armor[2], armor[3]));
    };

    if ui_shield_choice.trim().to_lowercase().as_str().contains("yes") {
        auto_string13.push_str(&format!("\nShield carried: {}  Bonus: {} Max Dex: {}  ACP: {}   Weight: {}  ", shield_name, shield[0], shield[1], shield[2], shield[3]));
    };
    auto_string13.push_str(&format!("{}          Initiative: {}\n", speed_list, init));
    auto_string13.push_str(&format!("Damage Reduction: {}\nResistances/Immunities: {}\n", damred, resistances));
    auto_string14.push_str("Attacks:\n");
    auto_string15.push_str("     Weapon           Attack Bonus  Damage    Critical   Type  Range  Notes:\n");
    auto_string16.push_str(&format!("{}", weapons_full_list));
    auto_string17.push_str(&format!("Base Attack Bonus: {}\n", bab_print));
    while bab_print > 5 {
        auto_string18.push_str(&format!("+{}/", bab_print));
        bab_print = bab_print - 5;
    };
    auto_string18.push_str(&format!("{}\n", bab_print));
    auto_string19.push_str(&format!("Grapple: {} = {} + {} + {} + {}", grapple, bab, str_mod, size_grapple_mod, misc_grapple)); //Add the modifiers and values
    auto_string20.push_str(&format!("\nSaves:\n"));
    auto_string21.push_str(&format!("Fortitude: {} = {} + {} + {} + {} + (Add temp modifiers here when needed)\n", save_total[0], base_saves[0], con_mod, save_magic[0], save_misc[0]));
    auto_string21.push_str(&format!("Reflex: {} = {} + {} + {} + {} + (Add temp modifiers here when needed)\n", save_total[1], base_saves[1], dex_mod, save_magic[1], save_misc[1]));
    auto_string21.push_str(&format!("Will: {} = {} + {} + {} + {} + (Add temp modifiers here when needed)\n", save_total[2], base_saves[2], wis_mod, save_magic[2], save_misc[2]));
    auto_string22.push_str("\n \n Skills: \n");
    for s in skills.iter() {

        let total = s.ranks + s.ability + s.misc_mod;

        auto_string23.push_str(&format!(
            "{}: +{} = {} + {} + {}\n",
            s.name,
            total,
            s.ranks,
            s.ability,
            s.misc_mod,
        ));
    };

    auto_string24.push_str("Magic:\n");
    auto_string25.push_str(&format!("{}\n", magic_block));
    if ui_companionchoice.trim().to_lowercase().as_str().contains("yes") {
        println!("Companion, Familiar, or Cohort: ");
        for c in companions.iter() {
            let cdex_mod = (c.cdex - 10)/2;
            auto_string26.push_str(&format!(
            "Name: {}   Creature Type: {}\n
            STR: {} DEX: {} CON: {} INT: {} WIS: {} CHA: {}\n
            Initiative: {}  Speed: {}  AC: {} = 10 + Dex mod: {} + Size: {} + Nat: {} + Misc. {}   
            Touch: {}   FF: {}\n
            HP: {}/{}   Grapple: {}\n
            FORT: {}\n REF: {}\n WILL: {}\n
            Attacks:\n  Weapon      Attack Bonus    Damage  Critical  Type  Range  Notes: \n",
            c.cname,
            c.ctype,
            c.cstr,
            c.cdex,
            c.ccon,
            c.cint,
            c.cwis,
            c.ccha,
            c.cinit,
            c.cspeed,
            c.cac,
            cdex_mod,
            c.csize,
            c.cnat,
            c.cacmisc,
            c.ctouch,
            c.cff,
            c.chp,
            c.chp,
            c.cgrapple,
            c.cfort,
            c.cref,
            c.cwill));
            auto_string26.push_str("\nAttacks:\n");
            auto_string26.push_str(&format!("     Weapon           Attack Bonus  Damage    Critical   Type  Range  Notes:\n"));
            for w in c.cweapons.iter() {
     
                let cat = w.category.to_lowercase();

                let total =
                    if cat.contains("mel") {
                        w.attack_bonus + str_mod + bab
                    }
                    else if cat.contains("ran") {
                        w.attack_bonus + dex_mod + bab
                    }
                    else if cat.contains("bow") {
                        w.attack_bonus + dex_mod + bab
                    }
                    else if cat.contains("throw") {
                        w.attack_bonus + dex_mod + bab
                    }
                    else if cat.contains("two") {
                        w.attack_bonus + str_mod + bab
                    }
                     else {
                        // fallback
                        w.attack_bonus + str_mod + bab
                    };
        
                    let strhalf = str_mod/2;

                    let dmgadd =
                    if cat.contains("mel") {
                        w.attack_bonus + str_mod
                    }
                    else if cat.contains("ran") {
                        w.attack_bonus
                    }
                    else if cat.contains("bow") {
                        w.attack_bonus
                    }
                    else if cat.contains("throw") {
                        w.attack_bonus + str_mod
                    }
                    else if cat.contains("two") {
                        w.attack_bonus + str_mod + strhalf
                    }
                     else {
                        // fallback
                        w.attack_bonus
                    };

                    println!(
                        "{}: +{} ({}) {}+{}  {} {} {}ft. Notes: {}\n",
                        w.name,
                        total,
                        w.attack_bonus,
                        w.damage,
                        dmgadd,
                        w.critical,
                        w.dtype,
                        w.range,
                        w.notes
                    );
            };
            println!("Skills: ");
            for s in c.cskills.iter() {
                let total = s.ranks + s.ability + s.misc_mod;
                auto_string26.push_str(&format!(
                    "{}: +{} = {} + {} + {}\n",
                    s.name,
                    total,
                    s.ranks,
                    s.ability,
                    s.misc_mod,
                ));
            };
            auto_string26.push_str(&format!("Feats, Racial Traits, and Class Features:\n"));
            for feat in &c.cfeats {
            auto_string26.push_str(&format!("-{}\n", feat));
            };
            auto_string26.push_str(&format!("Tricks: {}\n",c.ctricks));
            auto_string26.push_str(&format!("Description: {}\n",c.cdesc));
            auto_string26.push_str("Spells:\n");
                        for (lvl, block) in c.clspells.iter().enumerate() {

                            // -------- LEVEL HEADER ----------
                            if lvl < LEVEL_NAMES.len() {
                                auto_string26.push_str(&format!("{}:", LEVEL_NAMES[lvl]));
                            }

                            // -------- CORE STATS ----------
                            auto_string26.push_str(&format!(
                                "Known:{}  DC:{}  Per Day:{}  Bonus:{}\n",
                                block.known,
                                block.dc,
                                block.pd,
                                block.bonus
                            ));

                            // -------- SPELL NAMES ----------
                            if block.lspells.is_empty() {
                                auto_string26.push_str(&format!("No spells listed.\n"));
                            } else {
                                auto_string26.push_str(&format!("Spell List:\n"));
                                for spell in &block.lspells {
                                    auto_string26.push_str(&format!("{}, ", spell));
                                }
                                auto_string26.push_str(" ");
                            }
                        };
                auto_string26.push_str("\n");
        };
   
    };

    auto_string27.push_str("Feats, Racial Traits, and Class Features:\n");
     for feat in &feats {
            auto_string28.push_str(&format!("-{}\n", feat));
     }
    auto_string29.push_str("Equipment:\n");
    for stuff in &equipment {
            auto_string30.push_str(&format!("-{}\n", stuff));
    }
};
};
//-----------------------------------------------------
//The scratch sheet
//-----------------------------------------------------

println!("Any major notes?");

 let mut ui_major_notes = String::new();

    io::stdin()
        .read_line(&mut ui_major_notes)
        .expect("Failed to read major notes.");

 let major_notes: String = ui_major_notes.to_string();
    //Character name:
    println!("Character name?");

 let mut ui_character_name = String::new();

    io::stdin()
        .read_line(&mut ui_character_name)
        .expect("Failed to read name.");

 let character_name: String = ui_character_name.to_string();

 //Alias loop: 
    println!("Does the character have an alias or former name?  Please type Yes or No.");

    let mut ui_aliasbool = String::new();
    let mut ui_alias = String::new();

    loop {
        ui_aliasbool.clear();

        let bytes_read = io::stdin()
            .read_line(&mut ui_aliasbool)
            .expect("Failed to read alias choice.");

        // Prevent infinite loop on EOF
        if bytes_read == 0 {
            break;
        }

        match ui_aliasbool.trim().to_lowercase().as_str() {
            "yes" | "yes." => {
                println!("Please enter the other names separated by commas:");
                io::stdin()
                    .read_line(&mut ui_alias)
                    .expect("Failed to read alias");

                ui_alias = ui_alias.trim().to_string();
                break;
            }
            "no" | "no." => {
                ui_alias.clear(); // alias does not exist
                break;
            }
            _ => {
                println!("Please enter Yes or No.");
                continue;
            }
        }
    }

 //For the love of god, don't move these brackets!

 //Virtue/Vice optional rules
    println!("Are you using the optional Virtue/Vice field?  Please type Yes or No.");

    let mut ui_vvbool = String::new();
    let mut ui_virtue = String::new();
    let mut ui_vice = String::new();

    loop {
        ui_vvbool.clear();

        let bytes_read = io::stdin()
            .read_line(&mut ui_vvbool)
            .expect("Failed to read Virtue/Vice field choice.");

        // Prevent infinite loop on EOF
        if bytes_read == 0 {
            break;
        }

        match ui_vvbool.trim().to_lowercase().as_str() {
            "yes" | "yes." => {
                println!("Please enter character virtue:");
                io::stdin()
                    .read_line(&mut ui_virtue)
                    .expect("Failed to read virtue");

                ui_virtue = ui_virtue.trim().to_string();

                 println!("Please enter character vice:");
                io::stdin()
                    .read_line(&mut ui_vice)
                    .expect("Failed to read vice");

                ui_vice = ui_vice.trim().to_string();
                break;
            }
            "no" | "no." => {
                ui_vice.clear(); // vice does not exist
                ui_virtue.clear(); // virtue does not exist
                break;
            }
            _ => {
                println!("Please enter Yes or No.");
                continue;
            }
        }
    }

    //Player name segment: 
    println!("Include player name?  Please type Yes or No.");

    let mut ui_pnbool = String::new();
    let mut ui_player_name = String::new();

    loop {
        ui_pnbool.clear();

        let bytes_read = io::stdin()
            .read_line(&mut ui_pnbool)
            .expect("Failed to read player name choice.");

        // Prevent infinite loop on EOF
        if bytes_read == 0 {
            break;
        }

        match ui_pnbool.trim().to_lowercase().as_str() {
            "yes" | "yes." => {
                println!("Please enter the player's name:");
                io::stdin()
                    .read_line(&mut ui_player_name)
                    .expect("Failed to read player name");

                ui_player_name = ui_player_name.trim().to_string();
                break;
            }
            "no" | "no." => {
                ui_player_name.clear(); // player name does not exist
                break;
            }
            _ => {
                println!("Please enter Yes or No.");
                continue;
            }
        }
    }

//Species of character:
    println!("What species is this character?");

 let mut ui_species = String::new();

    io::stdin()
        .read_line(&mut ui_species)
        .expect("Failed to read species.");

 let species: String = ui_species.to_string();

 //Size.  This is an enum so it can assign modifications based on size.
     println!("What size is your character?  This will apply size modifications, to avoid that, list size as N.");

let mut size: char;
let mut ui_size = String::new();

loop {
    ui_size.clear();

    let bytes_read = io::stdin()
        .read_line(&mut ui_size)
        .expect("Failed to read size.");

    if bytes_read == 0 {
        // NEW COMMENT: EOF safety
        size = 'M';
        break;
    }

    match ui_size.trim().chars().next() {
        Some(c) => {
            let c = c.to_ascii_uppercase();
            match c {
                 'F'| 'T' | 'S' | 'M' | 'L' | 'H' | 'G' | 'C' | 'N' => {
                    size = c;
                    break;
                }
                _ => {
                    println!("Invalid size. Please enter correct Size.");
                    continue;
                }
            }
        }
        None => {
            println!("Invalid size. Please enter correct Size.");
            continue;
        }
    }
}

  let size_enum = match size {
        'F' => Size::Fine,
        'D' => Size::Diminutive,
        'T' => Size::Tiny,
        'S' => Size::Small,
        'M' => Size::Medium,
        'L' => Size::Large,
        'H' => Size::Huge,
        'G' => Size::Gargantuan,
        'C' => Size::Colossal,
        'N' => Size::Medium,
        _ => Size::Medium,
    };

      let (
        size_attack_mod,
        size_ac_mod,
        size_grapple_mod,
        space_ft,
        reach_ft,
        speed_mod,
    ) = match size_enum {
        Size::Fine        => ( 8,  8, -16,  1,  0,   0),
        Size::Diminutive  => ( 4,  4, -12,  1,  0,   0),
        Size::Tiny        => ( 2,  2,  -8,  2,  0,   0),
        Size::Small       => ( 1,  1,  -4,  5,  5,   0),
        Size::Medium      => ( 0,  0,   0,  5,  5,   0),
        Size::Large       => (-1, -1,   4, 10, 10, -10),
        Size::Huge        => (-2, -2,   8, 15, 15, -20),
        Size::Gargantuan  => (-4, -4,  12, 20, 20, -30),
        Size::Colossal    => (-8, -8,  16, 30, 30, -40),
    };

 println!("Size is {}", size);

 //Character gender
     println!("What gender is your character?");

 let mut ui_gender = String::new();

    io::stdin()
        .read_line(&mut ui_gender)
        .expect("Failed to read gender.");

 let gender: String = ui_gender.to_string();

 //Class, input as a string to allow for homebrew and side book classes as well as multiclassing.
     println!("What class or classes is/are your character?");

 let mut ui_class = String::new();

    io::stdin()
        .read_line(&mut ui_class)
        .expect("Failed to read class.");

 let class: String = ui_class.to_string();

 //Level input as an integer
     //println!("What is the character's total level?  Please input a number value without decimals.");

 let mut level: i32 = loop {
        println!("What is the character's total level?  Please input a number value without decimals.");
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        if let Ok(val) = input.trim().parse::<i32>() {
            break val;
        }

        println!("Invalid number, try again.");
    };

//Alignment, as a string.
     println!("What is your character's alignment?");

 let mut ui_alignment = String::new();

    io::stdin()
        .read_line(&mut ui_alignment)
        .expect("Failed to read alignment.");

 let alignment: String = ui_alignment.to_string();

 //Diety
     println!("What diety does your character worship?  If they don't, you can put None.");

 let mut ui_diety = String::new();

    io::stdin()
        .read_line(&mut ui_diety)
        .expect("Failed to read diety.");

 let diety: String = ui_diety.to_string();

 //Height
     println!("What is your character's height?  
            \n It will display as entered, so format it in any way you prefer.");

 let mut ui_height = String::new();

    io::stdin()
        .read_line(&mut ui_height)
        .expect("Failed to read height.");

 let height: String = ui_height.to_string();

 //Weight
     println!("What is your character's weight?  
            \n It will display as entered, so format it in any way you prefer.");

 let mut ui_weight = String::new();

    io::stdin()
        .read_line(&mut ui_weight)
        .expect("Failed to read weight.");

 let weight: String = ui_weight.to_string();

 //Appearance score segment
println!("Are you using Appearance scores? Please type Yes or No.");
let mut ui_appbool = String::new();
let mut ui_appearance = String::new();
let mut appearance: Option<i32> = None;

loop {
    ui_appbool.clear();

    let bytes_read = io::stdin()
        .read_line(&mut ui_appbool)
        .expect("Failed to read appearance choice.");

    if bytes_read == 0 {
        break;
    }

    match ui_appbool.trim().to_lowercase().as_str() {
        "yes" | "yes." => {
            println!("Please enter the appearance score as an integer:");

            ui_appearance.clear();
            io::stdin()
                .read_line(&mut ui_appearance)
                .expect("Failed to read appearance score");

              appearance = ui_appearance.trim().parse::<i32>().ok();

            match appearance {
                Some(value) => {
                //Some (value) changes it to bytes (it should still print normally)    
                appearance = Some(value);
                    break;
                }
                None => {
                    println!("That was not a valid integer. Please try again.");
                    continue;
                }
            }
        }
        "no" | "no." => {
            appearance = None;
            break;
        }
        _ => {
            println!("Please enter Yes or No.");
            continue;
        }
    }
}

//Does the character have a title?
     println!("Does the character have a title?  Please type Yes or No.");

    let mut ui_titlebool = String::new();
    let mut ui_title = String::new();

    loop {
        ui_titlebool.clear();

        let bytes_read = io::stdin()
            .read_line(&mut ui_titlebool)
            .expect("Failed to read title choice.");

        // Prevent infinite loop on EOF
        if bytes_read == 0 {
            break;
        }

        match ui_titlebool.trim().to_lowercase().as_str() {
            "yes" | "yes." => {
                println!("Please enter any titles separated by commas:");
                io::stdin()
                    .read_line(&mut ui_title)
                    .expect("Failed to read titles");

                ui_title = ui_title.trim().to_string();
                break;
            }
            "no" | "no." => {
                ui_title.clear(); // title does not exist
                break;
            }
            _ => {
                println!("Please enter Yes or No.");
                continue;
            }
        }
    }

//Backstory
    println!("Please enter a summary of the character's backstory.");

 let mut ui_backstory = String::new();

    io::stdin()
        .read_line(&mut ui_backstory)
        .expect("Failed to read backstory.");

 let backstory: String = ui_backstory.to_string();


//Theme song
        println!("Does the character have a theme song?  Please type Yes or No.");

    let mut ui_tsbool = String::new();
    let mut ui_theme_song = String::new();

    loop {
        ui_tsbool.clear();

        let bytes_read = io::stdin()
            .read_line(&mut ui_tsbool)
            .expect("Failed to read theme song choice.");

        // Prevent infinite loop on EOF
        if bytes_read == 0 {
            break;
        }

        match ui_tsbool.trim().to_lowercase().as_str() {
            "yes" |"yes." => {
                println!("Please enter the theme song:");
                io::stdin()
                    .read_line(&mut ui_theme_song)
                    .expect("Failed to read theme song");

                ui_theme_song = ui_theme_song.trim().to_string();
                break;
            }
            "no" | "no." => {
                ui_theme_song.clear(); // theme song does not exist
                break;
            }
            _ => {
                println!("Please enter Yes or No.");
                continue;
            }
        }
    }

    //EXP tracker
        println!("Do you plan to record EXP on the character sheet?  Please type Yes or No.");

    let mut ui_expbool = String::new();
    let mut ui_exp_total = String::new();

    loop {
        ui_expbool.clear();

        let bytes_read = io::stdin()
            .read_line(&mut ui_expbool)
            .expect("Failed to read exp choice.");

        // Prevent infinite loop on EOF
        if bytes_read == 0 {
            break;
        }

        match ui_expbool.trim().to_lowercase().as_str() {
            "yes" |"yes." => {
                println!("Please enter the experience point total:");
                io::stdin()
                    .read_line(&mut ui_exp_total)
                    .expect("Failed to read exp total");

                ui_exp_total = ui_exp_total.trim().to_string();
                break;
            }
            "no" | "no." => {
                ui_exp_total.clear(); // exp total does not exist
                break;
            }
            _ => {
                println!("Please enter Yes or No.");
                continue;
            }
        }
    }

//Description: 
    println!("Please enter a sensory description of your character.");

 let mut ui_description = String::new();

    io::stdin()
        .read_line(&mut ui_description)
        .expect("Failed to read description.");

 let description: String = ui_description.to_string();

//Age and birthday
    println!("Please enter your character's age.");

 let mut ui_age = String::new();

    io::stdin()
        .read_line(&mut ui_age)
        .expect("Failed to read age.");

 let age: String = ui_age.to_string();
    println!("Please enter your character's birthday.");

 let mut ui_birthday = String::new();

    io::stdin()
        .read_line(&mut ui_birthday)
        .expect("Failed to read birthday.");

 let birthday: String = ui_birthday.to_string();

//Motives: 
    println!("Please enter your character's motives.");

 let mut ui_motives = String::new();

    io::stdin()
        .read_line(&mut ui_motives)
        .expect("Failed to read motives.");

 let motives: String = ui_motives.to_string();

//Languages: 
    println!("Please list the languages your character speaks.");

 let mut ui_languages = String::new();

    io::stdin()
        .read_line(&mut ui_languages)
        .expect("Failed to read languages.");

 let languages: String = ui_languages.to_string();

//Minor notes:
    println!("Please list any minor notes.");

 let mut ui_m_notes = String::new();

    io::stdin()
        .read_line(&mut ui_m_notes)
        .expect("Failed to read minor notes.");

 let m_notes: String = ui_m_notes.to_string();

//Stats: Strength, Dex, Con, Int, Wis, and Cha.
println!("Stats can be rolled with four six-sided dice (dropping the lowest result and adding the others), 
        \n or by point buy or dice roller methods."); 
println!("Would you like to roll your stats yourself?");
//New framework:

    let mut ui_stat_choice = String::new();
    io::stdin()
        .read_line(&mut ui_stat_choice)
        .expect("Failed to read stat roll choice");

let mut ustats: Vec<i32> = Vec::new();
//Legacy match statement, the statements above were updated more recently.  This is left to show the original format.
    match ui_stat_choice.trim().to_lowercase().as_str() {
        "no" => {
            println!("Rolling stats automatically...");
            ustats = stat_roll();
        }
        "no." => {
            println!("Rolling stats automatically...");
            ustats = stat_roll();
        }
        "yes" => {
            println!("Enter your character's stats:");
            ustats = vec![
                read_stat("Strength"),   // prints "Enter Strength:"
                read_stat("Dexterity"),
                read_stat("Constitution"),
                read_stat("Intelligence"),
                read_stat("Wisdom"),
                read_stat("Charisma"),
            ];
        }
        "yes." => {
            println!("Enter your character's stats:");
            ustats = vec![
                read_stat("Strength"),   // prints "Enter Strength:"
                read_stat("Dexterity"),
                read_stat("Constitution"),
                read_stat("Intelligence"),
                read_stat("Wisdom"),
                read_stat("Charisma"),
            ];
        }
        _ => {
             println!("Invalid choice. Defaulting to automatic rolls.");
            ustats = stat_roll();
        }
     }

//Testing for floor math
let strength: i32 = *ustats.get(0).expect("Stats vector is empty"); 
let dexterity: i32 = *ustats.get(1).expect("Stats vector is empty"); 
let constitution: i32 = *ustats.get(2).expect("Stats vector is empty"); 
let intelligence: i32 = *ustats.get(3).expect("Stats vector is empty"); 
let wisdom: i32 = *ustats.get(4).expect("Stats vector is empty"); 
let charisma: i32 = *ustats.get(5).expect("Stats vector is empty"); 
// ^ dereference &i32 returned by get() so we store an owned i32, not a reference

//Prompt user to enter species modifiers.
let mut stat_adjs: Vec<i32> = Vec::new();
 println!("Enter any adjustments to stats as a number:");
            stat_adjs = vec![
                read_stat("Strength"),   // prints "Enter Strength:"
                read_stat("Dexterity"),
                read_stat("Constitution"),
                read_stat("Intelligence"),
                read_stat("Wisdom"),
                read_stat("Charisma"),
            ];

//Adjust stats according to the given modifiers.
let str_adj: i32 = *stat_adjs.get(0).expect("Stats vector is empty"); 
let dex_adj: i32 = *stat_adjs.get(1).expect("Stats vector is empty"); 
let con_adj: i32 = *stat_adjs.get(2).expect("Stats vector is empty"); 
let int_adj: i32 = *stat_adjs.get(3).expect("Stats vector is empty"); 
let wis_adj: i32 = *stat_adjs.get(4).expect("Stats vector is empty"); 
let cha_adj: i32 = *stat_adjs.get(5).expect("Stats vector is empty"); 

let temp_str: i32 = strength + str_adj;
let temp_dex: i32 = dexterity + dex_adj;
let temp_con:i32 = constitution + con_adj;
let temp_int:i32 = intelligence + int_adj;
let temp_wis: i32 = wisdom + wis_adj;
let temp_cha: i32 = charisma + cha_adj;

let strength: i32 = temp_str; 
let dexterity: i32 = temp_dex; 
let constitution: i32 = temp_con; 
let intelligence: i32 = temp_int; 
let wisdom: i32 = temp_wis; 
let charisma: i32 = temp_cha; 

//Modifier code:
let mut str_mod = ability_modifier(strength);
let mut dex_mod = ability_modifier(dexterity);
let mut con_mod = ability_modifier(constitution);
let mut int_mod = ability_modifier(intelligence);
let mut wis_mod = ability_modifier(wisdom);
let mut cha_mod = ability_modifier(charisma);

//Hit dice collection: 
println!("Do you want to roll hit points yourself?  Otherwise, the program will roll Hit Points.");

    let mut ui_hp_choice = String::new();
    io::stdin()
        .read_line(&mut ui_hp_choice)
        .expect("Failed to read HP roll choice");

let mut hd_amounts: Vec<i32> = Vec::new();
let mut base_hp: i32 = 0;
let mut hp: i32 = 0;
let mut rolled_hp: i32 = 0;

    match ui_hp_choice.trim().to_lowercase().as_str() {
        "no" => {
            println!("How many of each die to roll:");
            hd_amounts = vec![
                read_stat("d4"),   // prints "d4:"
                read_stat("d6"),
                read_stat("d8"),
                read_stat("d10"),
                read_stat("d12"),
            ];
            println!("Rolling HP automatically...");
        }
        "no." => {
            println!("How many of each die to roll:");
            hd_amounts = vec![
                read_stat("d4"),   // prints "d4:"
                read_stat("d6"),
                read_stat("d8"),
                read_stat("d10"),
                read_stat("d12"),
            ];
            println!("Rolling HP automatically...");
        }
        "yes" => {
             rolled_hp = read_stat("HP roll total without Con modifier");
        }
        "yes." => {
             rolled_hp = read_stat("HP roll total without Con modifier");
        }
        _ => {
             println!("Invalid choice. Defaulting to 4.");
            rolled_hp = 4;
        }
     }

//Convert input for math.
let d4_amount: i32 = 0;
let d6_amount: i32 =  0;
let d8_amount: i32 =  0;
let d10_amount: i32 = 0;
let d12_amount: i32 =  0;

let con_add: i32 = ((level as f32) * (con_mod as f32)).floor() as i32;

 match ui_hp_choice.trim().to_lowercase().as_str() {
        "no" => {
           let d4_amount: i32 = *hd_amounts.get(0).expect("Stats vector is empty"); 
           let d6_amount: i32 = *hd_amounts.get(1).expect("Stats vector is empty"); 
           let d8_amount: i32 = *hd_amounts.get(2).expect("Stats vector is empty"); 
           let d10_amount: i32 = *hd_amounts.get(3).expect("Stats vector is empty"); 
           let d12_amount: i32 = *hd_amounts.get(4).expect("Stats vector is empty"); 

            for _ in 0..d4_amount {
                base_hp += roll_1d4();
            }
            for _ in 0..d6_amount {
                base_hp += roll_1d6();
            }
            for _ in 0..d8_amount {
                base_hp += roll_1d8();
            }
            for _ in 0..d10_amount {
                base_hp += roll_1d10();
            }
            for _ in 0..d12_amount {
                base_hp += roll_1d12();
            }
           hp = con_add + base_hp;
        }
        "no." =>   {
           let d4_amount: i32 = *hd_amounts.get(0).expect("Stats vector is empty"); 
           let d6_amount: i32 = *hd_amounts.get(1).expect("Stats vector is empty"); 
           let d8_amount: i32 = *hd_amounts.get(2).expect("Stats vector is empty"); 
           let d10_amount: i32 = *hd_amounts.get(3).expect("Stats vector is empty"); 
           let d12_amount: i32 = *hd_amounts.get(4).expect("Stats vector is empty"); 

             for _ in 0..d4_amount {
                base_hp += roll_1d4();
            }
            for _ in 0..d6_amount {
                base_hp += roll_1d6();
            }
            for _ in 0..d8_amount {
                base_hp += roll_1d8();
            }
            for _ in 0..d10_amount {
                base_hp += roll_1d10();
            }
            for _ in 0..d12_amount {
                base_hp += roll_1d12();
            }
           
           hp = con_add + base_hp;
        }
        "yes" => {
           hp = con_add + rolled_hp;
        }
        "yes." => {
           hp = con_add + rolled_hp;
        }
        _ => {
           hp = con_add + rolled_hp;
        }
     }

//Enter armor and shield
let mut ui_armor = String ::new();
let mut ui_shield = String::new();
let mut armor: Vec<i32> = Vec::new();
let mut shield: Vec<i32> = Vec::new();
let mut ui_armor_choice = String ::new();
let mut armor_name = String::new();
let mut ui_shield_choice = String ::new();
let mut shield_name = String::new();

println!("Please enter Armor and Shield information: ");
println!("Does your character wear armor?");
io::stdin()
        .read_line(&mut ui_armor_choice)
        .expect("Failed to read armor choice");
match ui_armor_choice.trim().to_lowercase().as_str() {
        "yes"|"yes." => {
           println!("Please enter armor name: ");

    io::stdin()
        .read_line(&mut ui_armor)
        .expect("Failed to read armor name.");

        armor_name = ui_armor.to_string();
            armor = vec![
                read_stat("armor bonus"),
                read_stat("armor max dexterity"),
                read_stat("armor check penalty"),
                read_stat("armor weight"),
            ];
        }
        "no" | "no." => {
             armor_name = "None".to_string();
             armor = vec![0, 500, 0, 0];
        }
        _ => {
             armor_name = "None".to_string();
             armor = vec![0, 500, 0, 0];
        }
     }

println!("Does your character use a shield?");
io::stdin()
        .read_line(&mut ui_shield_choice)
        .expect("Failed to read shield choice");
match ui_shield_choice.trim().to_lowercase().as_str() {
        "yes"|"yes." => {
           println!("Please enter shield name: ");

    io::stdin()
        .read_line(&mut ui_shield)
        .expect("Failed to read shield name.");

        shield_name = ui_shield.to_string();
            shield = vec![
                read_stat("shield bonus"),
                read_stat("shield max dexterity"),
                read_stat("shield check penalty"),
                read_stat("shield weight"),
            ];
        }
        "no" | "no." => {
             shield_name = "None".to_string();
             shield = vec![0, 500, 0, 0];
        }
        _ => {
             shield_name = "None".to_string();
             shield = vec![0, 500, 0, 0];
        }
     }
//Calculate AC
let mut ac: i32 = 0;
let mut acdex: i32 = 0;
let mut nat: i32 = 0;
let mut deflect: i32 = 0;
let mut misc:i32 = 0;

if armor[1] < dex_mod {
    acdex = *armor.get(1).expect("Armor vector is empty"); 
} else {
    acdex = dex_mod;
}

if shield[1] < dex_mod {
    acdex = *shield.get(1).expect("Armor vector is empty"); 
} else {
    acdex = dex_mod;
}

println!("Please enter any AC modifiers: ");
nat = read_stat("natural armor");
deflect = read_stat("deflection bonus");
misc = read_stat("miscellaneous modifiers");

ac = 10 + armor[0] + shield[0] + acdex + size_ac_mod + nat + deflect + misc ;
let mut touch_ac = 10 + acdex + size_ac_mod + deflect ;
let mut ff_ac =  10 + armor[0] + shield[0] + size_ac_mod + nat + deflect + misc ;

//Speeds:
let mut speeds: HashMap<String, i32> = HashMap::new();
let mut base_speed = 30;
let mut speed_choice = String::new();

println!("Does your character have any modes of movement aside from base speed?");
io::stdin()
        .read_line(&mut speed_choice)
        .expect("Failed to read speed choice");
match speed_choice.trim().to_lowercase().as_str() {
        "yes"|"yes." => loop {
            println!("Please enter the speed type, such as 'fly', 'swim', etc.  If finished, type 'done'.");
             let mut key = String::new();
                io::stdin().read_line(&mut key).unwrap();
                let key = key.trim().to_string();

                if key.to_lowercase() == "done" {
                    break;
                }

        println!("Enter {} speed:", key);

            let mut input = String::new();
                io::stdin().read_line(&mut input).unwrap();

                if let Ok(val) = input.trim().parse::<i32>() {
                    speeds.insert(key, val);
                } else {
                    println!("Invalid number.");
                }
    }

        "no" | "no." => {
             base_speed = read_stat("base speed");
        }
        _ => {
             base_speed = 30;
        }
     }

let final_speed = (base_speed + speed_mod).max(5);

//Damage Reduction, resistances, and immunities: 
    println!("Please list any damage reduction you have or type 'None'.");

 let mut ui_damred = String::new();

    io::stdin()
        .read_line(&mut ui_damred)
        .expect("Failed to read damage reduction.");

 let damred: String = ui_damred.to_string();

     println!("Please list any resistances and immunities your character has.");

 let mut ui_resistances = String::new();

    io::stdin()
        .read_line(&mut ui_resistances)
        .expect("Failed to read resistances.");

 let resistances: String = ui_resistances.to_string();

 //Weapons and attacks:
    let mut weapons: Vec<Weapon> = Vec::new();

loop {
            println!("Please enter the name of each weapon.  If finished, type 'done'.");
             let mut name = String::new();
                io::stdin().read_line(&mut name).unwrap();
                let name = name.trim().to_string();

                if name.to_lowercase() == "done" {
                    if weapons.is_empty() == true {
                    let name = "None".to_string();
                    let attack_bonus = 0;
                    let damage = "-".to_string() ;
                    let critical = "-".to_string();
                    let dtype = "-".to_string();
                    let range = "-".to_string();
                    let category = "melee".to_string();
                    let notes = "-".to_string();
                    let weapon = Weapon {
                            name,
                            attack_bonus,
                            damage,
                            critical,
                            dtype,
                            range,
                            category,
                            notes,
                        };
                        weapons.push(weapon);
                    }
                    break;
                }

                let attack_bonus = read_i32("Enter attack bonus:");
                let damage = read_string("Enter damage (example: 1d8+3):");
                let critical = read_string("Enter critical (example: 19-20/x2):");
                let dtype = read_string("Enter damage type: ");
                let range = read_string("Enter range:");
                let category = read_string("Enter category as 'melee', 'bow', 'thrown', 'ranged', or 'two handed'.  It will default to melee if invalid."); 
                let notes = read_string("Enter notes:");

                // This builds one Weapon object.
                let weapon = Weapon {
                    name,
                            attack_bonus,
                            damage,
                            critical,
                            dtype,
                            range,
                            category,
                            notes,
                };

        // Add the weapon into the vector list.
        weapons.push(weapon);
    }



//Base attack Bonus:

 let mut bab: i32 = 0;
    bab = read_i32("Please enter your base attack bonus for your highest attack ONLY.");

//Grapple: 
let mut misc_grapple: i32 = 0;
misc_grapple = read_i32("Please enter any miscellaneous grapple modifiers.");

let mut grapple = bab + str_mod + size_grapple_mod + misc_grapple;

//Saves: 
let mut base_saves:Vec<i32> = Vec::new();
let mut save_magic: Vec<i32> = Vec::new();
let mut save_misc: Vec<i32> = Vec::new();

let fort = read_i32("Enter base fortitude save: ");
base_saves.push(fort);
let reflex = read_i32("Enter base reflex save: ");
base_saves.push(reflex);
let will = read_i32("Enter base will save: ");
base_saves.push(will);

let fmag = read_i32("Enter magic modifiers for fortitude save: ");
save_magic.push(fmag);
let rmag = read_i32("Enter magic modifiers for reflex save: ");
save_magic.push(rmag);
let wmag = read_i32("Enter magic modifiers for will save: ");
save_magic.push(wmag);

let fmisc = read_i32("Enter miscellaneous modifiers to fortitude save: ");
save_misc.push(fmisc);
let rmisc = read_i32("Enter miscellaneous modifiers to reflex save: ");
save_misc.push(fort);
let wmisc = read_i32("Enter miscellaneous modifiers to will save: ");
save_misc.push(wmisc);

let mut save_total: Vec<i32> = Vec::new();
save_total.push(base_saves[0] + con_mod + save_magic[0] + save_misc[0]);
save_total.push(base_saves[1] + dex_mod + save_magic[1] + save_misc[1]);
save_total.push(base_saves[2] + wis_mod + save_magic[2] + save_misc[2]);

//Skills: 
 #[derive(Hash, Eq, PartialEq, Debug)]
struct Skill {
    name: String,
    ranks: i32,
    ability: i32,
    misc_mod: i32,
}

let mut app_mod_choice = String::new();
         if ui_appearance.is_empty() {
         } else {
           app_mod_choice = read_string("Are you using the Appearance modifier for Perform skills?");
         }

let str_skills = vec! {
    "Climb",
    "Jump",
    "Swim"
};

let dex_skills = vec! {
    "Balance",
    "Escape Artist",
    "Hide",
    "Move Silently",
    "Open Lock",
    "Ride",
    "Sleight of Hand",
    "Tumble",
    "Use Rope",
};

let int_skills  = vec! {
    "Appraise",
    "Decipher Script",
    "Disable Device",
    "Forgery",
    "Search",
    "Spellcraft",
};
let wis_skills = vec! {
    "Heal",
    "Listen",
    "Sense Motive",
    "Spot",
    "Survival",
};
let cha_skills = vec! {
    "Bluff",
    "Diplomacy",
    "Disguise",
    "Gather Information",
    "Handle Animal",
    "Intimidate",
    "Use Magic Device",
};
let mut craft_skills: Vec<String> = Vec::new();
let mut know_skills: Vec<String> = Vec::new();
let mut prof_skills: Vec<String> = Vec::new();
let mut perf_skills: Vec<String> = Vec::new();

let mut skills: Vec<Skill> = Vec::new();

println!("Please enter the ranks and any miscellaneous modifier for each skill.  If you don't have ranks in a skill, type '0'.");

let conname = "Concentration".to_string();
let conrank = read_i32("Enter Concentration skill ranks: ");
let conmisc = read_i32("Enter Concentration skill miscellaneous modifier: ");
let con_skill = Skill {
    name : conname,
    ranks : conrank,
    ability : con_mod,
    misc_mod : conmisc,
};

skills.push(con_skill);

//Strength skills
for sstr in str_skills.iter() {

    let name = sstr.to_string();

    println!("Ranks for {}:", sstr);

    let ranks: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,   // break with value, NOT return
            Err(_) => println!("Invalid number, try again."),
        }
    };

    println!("Miscellaneous modifier for {}:", sstr);

    let misc_mod: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,
            Err(_) => println!("Invalid number, try again."),
        }
    };

    let ability = str_mod;

    let skill = Skill {
        name,
        ranks,
        ability,
        misc_mod,
    };

    skills.push(skill);
}

//Dex skills
for sdex in dex_skills.iter() {

    let name = sdex.to_string();

    println!("Ranks for {}:", sdex);

    let ranks: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,   // break with value, NOT return
            Err(_) => println!("Invalid number, try again."),
        }
    };

    println!("Miscellaneous modifier for {}:", sdex);

    let misc_mod: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,
            Err(_) => println!("Invalid number, try again."),
        }
    };

    let ability = dex_mod;

    let skill = Skill {
        name,
        ranks,
        ability,
        misc_mod,
    };

    skills.push(skill);
}

//Intelligence skills
for sint in int_skills.iter() {

    let name = sint.to_string();

    println!("Ranks for {}:", sint);

    let ranks: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,   // break with value, NOT return
            Err(_) => println!("Invalid number, try again."),
        }
    };

    println!("Miscellaneous modifier for {}:", sint);

    let misc_mod: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,
            Err(_) => println!("Invalid number, try again."),
        }
    };

    let ability = int_mod;

    let skill = Skill {
        name,
        ranks,
        ability,
        misc_mod,
    };

    skills.push(skill);
}

//Wisdom skills
for swis in wis_skills.iter() {

    let name = swis.to_string();

    println!("Ranks for {}:", swis);

    let ranks: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,   // break with value, NOT return
            Err(_) => println!("Invalid number, try again."),
        }
    };

    println!("Miscellaneous modifier for {}:", swis);

    let misc_mod: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,
            Err(_) => println!("Invalid number, try again."),
        }
    };

    let ability = wis_mod;

    let skill = Skill {
        name,
        ranks,
        ability,
        misc_mod,
    };

    skills.push(skill);
}

//Charisma skills
for scha in cha_skills.iter() {

    let name = scha.to_string();

    println!("Ranks for {}:", scha);

    let ranks: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,   // break with value, NOT return
            Err(_) => println!("Invalid number, try again."),
        }
    };

    println!("Miscellaneous modifier for {}:", scha);

    let misc_mod: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,
            Err(_) => println!("Invalid number, try again."),
        }
    };

    let ability = cha_mod;

    let skill = Skill {
        name,
        ranks,
        ability,
        misc_mod,
    };

    skills.push(skill);
}

//Craft skills
    loop {
                println!("Please enter the name of the craft skill, such as 'woodworking.'  If finished, type 'done'.");
                 let mut key = String::new();
                    io::stdin().read_line(&mut key).unwrap();
                    let key = key.trim().to_string();

                    if key.to_lowercase() == "done" {
                        break;
                    }
                       let craft_name = format! ("Craft: ({})", key);
                       let name = craft_name;

                       craft_skills.push(name);
    }

for scraft in craft_skills.iter() {

    let name = scraft.to_string();

    println!("Ranks for {}:", scraft);

    let ranks: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,   // break with value, NOT return
            Err(_) => println!("Invalid number, try again."),
        }
    };

    println!("Miscellaneous modifier for {}:", scraft);

    let misc_mod: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,
            Err(_) => println!("Invalid number, try again."),
        }
    };

    let ability = int_mod;

    let skill = Skill {
        name,
        ranks,
        ability,
        misc_mod,
    };

    skills.push(skill);
}

//Knowledge skills
    loop {
                println!("Please enter the name of the Knowledge skill, such as 'arcana.'  If finished, type 'done'.");
                 let mut key = String::new();
                    io::stdin().read_line(&mut key).unwrap();
                    let key = key.trim().to_string();

                    if key.to_lowercase() == "done" {
                        break;
                    }
                       let know_name = format! ("Knowledge: ({})", key);
                       let name = know_name;

                       know_skills.push(name);
    }

for sknow in know_skills.iter() {

    let name = sknow.to_string();

    println!("Ranks for {}:", sknow);

    let ranks: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,   // break with value, NOT return
            Err(_) => println!("Invalid number, try again."),
        }
    };

    println!("Miscellaneous modifier for {}:", sknow);

    let misc_mod: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,
            Err(_) => println!("Invalid number, try again."),
        }
    };

    let ability = int_mod;

    let skill = Skill {
        name,
        ranks,
        ability,
        misc_mod,
    };

    skills.push(skill);
}

//Profession skills
    loop {
                println!("Please enter the name of the profession skill, such as 'sailor.'  If finished, type 'done'.");
                 let mut key = String::new();
                    io::stdin().read_line(&mut key).unwrap();
                    let key = key.trim().to_string();

                    if key.to_lowercase() == "done" {
                        break;
                    }
                       let prof_name = format! ("Profession: ({})", key);
                       let name = prof_name;

                       prof_skills.push(name);
    }

for sprof in prof_skills.iter() {

    let name = sprof.to_string();

    println!("Ranks for {}:", sprof);

    let ranks: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,   // break with value, NOT return
            Err(_) => println!("Invalid number, try again."),
        }
    };

    println!("Miscellaneous modifier for {}:", sprof);

    let misc_mod: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,
            Err(_) => println!("Invalid number, try again."),
        }
    };

    let ability = wis_mod;

    let skill = Skill {
        name,
        ranks,
        ability,
        misc_mod,
    };

    skills.push(skill);
}

let mut app_mod : i32 = 0;
    if let Some(val) = appearance {
        app_mod = ability_modifier(val);
    } else {
    app_mod = 0;
    };


//Perform skills
    loop {
                println!("Please enter the name of the perform skill, such as 'wind instrument.'  If finished, type 'done'.");
                 let mut key = String::new();
                    io::stdin().read_line(&mut key).unwrap();
                    let key = key.trim().to_string();

                    if key.to_lowercase() == "done" {
                        break;
                    }
                       let perf_name = format! ("Perform: ({})", key);
                       let name = perf_name;

                       perf_skills.push(name);
    }

for sperf in perf_skills.iter() {

    let name = sperf.to_string();

    println!("Ranks for {}:", sperf);

    let ranks: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,   // break with value, NOT return
            Err(_) => println!("Invalid number, try again."),
        }
    };

    println!("Miscellaneous modifier for {}:", sperf);

    let misc_mod: i32 = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(val) => break val,
            Err(_) => println!("Invalid number, try again."),
        }
    };

      let ability =
        match app_mod_choice.trim().to_lowercase().as_str() {
            "yes" | "yes." => app_mod,
            _ => cha_mod,
        };

    let skill = Skill {
        name,
        ranks,
        ability,
        misc_mod,
    };

    skills.push(skill);
}

//Magic section: 
let mut ui_magicchoice = String::new();
let mut ui_specialtychoice = String::new();
let mut ui_prohibitedchoice = String::new();
let mut ui_spellchoice = String::new();
let mut ui_ragechoice = String::new();
let mut ui_turnchoice = String::new();
let mut ui_domainchoice = String::new();
let mut domain1n = String::new();
let mut domain1d = String :: new();
let mut domain2n = String::new();
let mut domain2d = String ::new();
let mut specialty = String::new();
let mut prohibited = String::new();
let mut sfc: i32 = 0;
 #[derive(Hash, Eq, PartialEq, Clone, Debug)]
struct Spell_lvl {
    known: i32,
    dc: i32,
    pd: i32,
    bonus: i32,
    lspells: Vec<String>
}

let mut spells: Vec<Spell_lvl> = Vec::new();
let spell_levels = vec! {
    "Cantrips",
    "First Level Spells",
    "Second Level Spells",
    "Third Level Spells",
    "Fourth Level Spells",
    "Fifth Level Spells",
    "Sixth Level Spells",
    "Seventh Level Spells",
    "Eighth Level Spells",
    "Ninth Level Spells",
    "Tenth Level Spells",
    "This program does not accept spells beyond tenth level, please type 'done'"
};
let mut rage: Vec<i32> = Vec::new();
rage = vec!{0,0,0,0,0};
//collects misc additions to turns per day, turning check, turning damage, and collects relevant class level
let mut turn: Vec<i32> = Vec::new();
let mut turnpd: i32 = 0;
let mut turncmod: i32 = 0;
let mut turndam: i32 = 0;

println!("Does your character have any type of spells, rage, turn/rebuke, or access to domains?");
io::stdin()
        .read_line(&mut ui_magicchoice)
        .expect("Failed to read magic choice");
        if ui_magicchoice.trim().to_lowercase().as_str().contains("yes") {
            println!("Does your character have access to cleric domains?");
            io::stdin()
                .read_line(&mut ui_domainchoice)
                .expect("Failed to read domain choice");
            if ui_domainchoice.trim().to_lowercase().as_str().contains("yes") {
            domain1n = read_string("Please enter the first domain name: ");
            domain1d = read_string("Please enter the first domain power: ");
            domain2n = read_string("Please enter the second domain name: ");
            domain2d = read_string("Please enter the second domain power: ");
            };
            println!("Does your character have access to a wizard specialty?");
            io::stdin()
                .read_line(&mut ui_specialtychoice)
                .expect("Failed to read specialty choice");
            if ui_specialtychoice.trim().to_lowercase().as_str().contains("yes") {
            specialty = read_string("Please enter specialty: ");
            };
            println!("Does your character have a forbidden school of magic?");
            io::stdin()
                .read_line(&mut ui_prohibitedchoice)
                .expect("Failed to read prohibited choice");
            if ui_prohibitedchoice.trim().to_lowercase().as_str().contains("yes") {
                prohibited = read_string("Please enter prohibited school: ");
            };
            sfc = read_i32("Please enter spell failure chance as a whole number without the percent sign:");
            //Spells are listed and spell level details are collected:
            println!("Does your character have access to spells?");
            io::stdin()
                .read_line(&mut ui_spellchoice)
                .expect("Failed to read spell choice");
                if ui_spellchoice.trim().to_lowercase().as_str().contains("yes") {
                    println!("For each spell level, enter spells known, save DC, spells per-day, and any bonus spells when asked:");
                    for levels in &spell_levels {
                        println!("Do you have any {}?  When finished, type 'done'.", levels);
                                         let mut lvlchoice = String::new();
                                            io::stdin().read_line(&mut lvlchoice).unwrap();
                                            let lvlchoice = lvlchoice.trim().to_string();

                                            if lvlchoice.to_lowercase() == "done" {
                                                break;
                                            };

                                            if lvlchoice.to_lowercase() == "yes" {
                                                let known = read_i32("Enter number known: ");
                                                let dc = read_i32("Enter save DC: ");
                                                let pd = read_i32("Enter number per day: ");
                                                let bonus = read_i32("Enter the number of bonus spells: ");
                                                let mut lspell: Vec<String> = Vec::new();
                                                loop {
                                                        println!("Please enter each spell you know at this level.  If you don't know any, type 'None' and when finished, type 'done'.");
                                                           let mut spellk = String::new();
                                                           io::stdin().read_line(&mut spellk).unwrap();
                                                           let spellk = spellk.trim().to_string();

                                                            if spellk.to_lowercase() == "done" {
                                                                break;
                                                            }
                                                lspell.push(spellk);
                                                };

                                                // This builds one Spells object.
                                                let spell_lvl = Spell_lvl {
                                                            known,
                                                            dc,
                                                            pd,
                                                            bonus,
                                                            lspells: lspell,
                                                };

                                            // Add the spell level info into the vector list.
                                            spells.push(spell_lvl);
                                            };
                                };
                };
            println!("Does your character have access to rage?");
            io::stdin()
                .read_line(&mut ui_ragechoice)
                .expect("Failed to read rage choice");
            if ui_ragechoice.trim().to_lowercase().as_str().contains("yes") {
            let ragepd = read_i32("Please enter rages per day: ");
            let ragedur =  read_i32("Please enter rage duration: ");
            let ragestr =  read_i32("Please enter rage strength/constitution bonus: ");
            let ragewill =  read_i32("Please enter rage bonus to Will saves: ");
            let rageac =  read_i32("Please enter rage AC penalty: ");
            rage = vec![ragepd, ragedur,ragestr,ragewill,rageac];
            };
            println!("Does your character have access to turn/rebuke undead?");
            io::stdin()
                .read_line(&mut ui_turnchoice)
                .expect("Failed to read turn/rebuke choice");
            if ui_turnchoice.trim().to_lowercase().as_str().contains("yes") {
            let turn1 = read_i32("Please enter any bonus turning attempts per day: "); 
            let turn2 = read_i32("Please enter any miscellaneous turning check bonus: "); 
            let turn3 = read_i32("Please enter any miscellaneous bonus to turning damage: "); 
            let turn4 = read_i32("Please enter relevant level for turn/rebuke: "); 
            turn = vec![turn1, turn2, turn3, turn4];
            turnpd = 3 + cha_mod + turn[0];
            turncmod = cha_mod + turn[1];
            turndam = turn[3] + cha_mod + turn[2];
            };
        };



//Animal companion, familiar, or cohort:
let mut ui_companionchoice = String::new();
let mut loopcounter = 0;
 #[derive(Hash, Eq, PartialEq, Debug)]
struct Companion {
    cname: String,
    ctype: String,
    cstr: i32,
    cdex: i32,
    ccon: i32,
    cint: i32,
    cwis: i32,
    ccha: i32,
    cinit: i32,
    cspeed: String,
    csize: i32,
    cnat: i32,
    cacmisc: i32,
    cac: i32,
    ctouch: i32,
    cff: i32,
    chp: i32,
    cgrapple: i32,
    cfort: i32,
    cref: i32,
    cwill: i32,
    cweapons: Vec<Weapon>,
    cskills: Vec<Skill>,
    cfeats: Vec<String>,
    ctricks: String,
    cdesc: String,
    clspells: Vec<Spell_lvl>
}
let mut companions: Vec<Companion> = Vec::new();
const LEVEL_NAMES: [&str; 12] = [
    "Cantrips",
    "First Level",
    "Second Level",
    "Third Level",
    "Fourth Level",
    "Fifth Level",
    "Sixth Level",
    "Seventh Level",
    "Eighth Level",
    "Ninth Level",
    "Tenth Level",
    "This program does not support spells beyond tenth level, please type 'done'"
];
let mut cui_magicchoice = String::new();
let mut cui_specialtychoice = String::new();
let mut cui_prohibitedchoice = String::new();
let mut cui_spellchoice = String::new();
let mut cui_ragechoice = String::new();
let mut cui_turnchoice = String::new();
let mut cui_domainchoice = String::new();
let mut cdomain1n = String::new();
let mut cdomain1d = String :: new();
let mut cdomain2n = String::new();
let mut cdomain2d = String ::new();
let mut cspecialty = String::new();
let mut cprohibited = String::new();
let mut csfc: i32 = 0;
let mut crage: Vec<i32> = Vec::new();
crage = vec!{0,0,0,0,0};
//collects misc additions to turns per day, turning check, turning damage, and collects relevant class level
let mut cturn: Vec<i32> = Vec::new();
let mut cturnpd: i32 = 0;
let mut cturncmod: i32 = 0;
let mut cturndam: i32 = 0;

ui_companionchoice = read_string("Does your character have a familiar, animal companion, or any cohorts?");
    if ui_companionchoice.trim().to_lowercase().as_str().contains("yes") {
    let mut companion_amount = read_i32("How many familiars, companions, or cohorts do you have?");
    loop {
        if loopcounter >= companion_amount {
            break;
        };
        loopcounter += 1;
        let cname = read_string("Please enter the creature's name: ");
        let ctype = read_string("Please enter if this is a familar, animal companion, or cohort, and the species: ");
        let mut cstr: i32 = 0;
        let mut cdex: i32 = 0;
        let mut ccon: i32 = 0;
        let mut cint: i32 = 0;
        let mut cwis: i32 = 0;
        let mut ccha: i32 = 0;
        let cstatchoice = read_string("Would you like to roll companion stats?  They will generate automatically otherwise.  If you do not know the racial modifiers, entering the stats is recommended.");
        if cstatchoice.trim().to_lowercase().as_str().contains("yes") {
        cstr = read_i32("Please enter strength:");
        cdex = read_i32("Please enter constitution:");
        ccon = read_i32("Please enter dexterity:");
        cint = read_i32("Please enter intelligence:");
        cwis = read_i32("Please enter wisdom:");
        ccha = read_i32("Please enter charisma:");
        } else {
        cstr = roll_4d6();
        cdex = roll_4d6();
        ccon = roll_4d6();
        cint = roll_4d6();
        cwis = roll_4d6();
        ccha = roll_4d6();
        let cstrplus = read_i32("Please enter any adjustments to strength:");
        let cdexplus = read_i32("Please enter any adjustments to dexterity:");
        let cconplus = read_i32("Please enter any adjustments to constitution:");
        let cintplus = read_i32("Please enter any adjustments to intelligence:");
        let cwisplus = read_i32("Please enter any adjustments to wisdom:");
        let cchaplus = read_i32("Please enter any adjustments to charisma:");
        cstr = cstr + cstrplus;
        cdex = cdex + cdexplus;
        ccon = ccon + cconplus;
        cint = cint + cintplus;
        cwis = cwis + cwisplus;
        ccha = ccha + cchaplus;
        };

        let cinitplus = read_i32("Enter any modifier to the creature's initiative: ");
        let cinit = cinitplus + ((cdex-10)/2);
        let cspeed = read_string("Please enter total speed in any format desired (You can note othe rmodes of movement in parenthesis.)");
        let cdex_mod: i32 = (cdex -10)/2 ;
        let csizechoice = read_string("Please enter the first letter of companion size: ");
        let csize: i32 = match csizechoice.trim().to_uppercase().as_str() {
                "F" => 8,
                "D" => 4,
                "T" => 2,
                "S" => 1,
                "M" => 0,
                "L" => -1,
                "H" => -2,
                "G" => -4,
                "C" => -8,
                "N" => 0,
                _ => 0
        };
        let cnat = read_i32("Enter companion natural armor: ");
        let cacmisc = read_i32("Enter any misc modifier for companion AC: ");
        let cac = 10 + cdex_mod + csize + cnat + cacmisc;
        let ctouch = 10 + cdex_mod + csize + cacmisc;
        let cff = 10 + csize + cnat + cacmisc;
        let mut chp: i32 = 0;
        let mut chp_base = 0;
        let chp_conmod = (ccon - 10)/2;
        let mut chp_conadd = 0;
        let chpchoice = read_string("Do you want to roll HP for your companion?");
        if chpchoice.trim().to_lowercase().as_str().contains("yes") {
            chp = read_i32("Enter rolled HP with con modifier added per Hit Die: ");
        } else {
            let chdnum = read_i32("Please enter the TOTAL number of Hit Dice the creature has: ");
            println!("How many of each die to roll:");
            let chd_amounts = vec![
                read_stat("d4"),   // prints "d4:"
                read_stat("d6"),
                read_stat("d8"),
                read_stat("d10"),
                read_stat("d12"),
            ];
            println!("Rolling HP automatically...");
            chp_conadd = chp_conmod * chdnum;
            let d4_amount: i32 = *chd_amounts.get(0).expect("Stats vector is empty"); 
           let d6_amount: i32 = *chd_amounts.get(1).expect("Stats vector is empty"); 
           let d8_amount: i32 = *chd_amounts.get(2).expect("Stats vector is empty"); 
           let d10_amount: i32 = *chd_amounts.get(3).expect("Stats vector is empty"); 
           let d12_amount: i32 = *chd_amounts.get(4).expect("Stats vector is empty"); 

            for _ in 0..d4_amount {
                chp_base += roll_1d4();
            }
            for _ in 0..d6_amount {
                chp_base += roll_1d6();
            }
            for _ in 0..d8_amount {
                chp_base += roll_1d8();
            }
            for _ in 0..d10_amount {
                chp_base += roll_1d10();
            }
            for _ in 0..d12_amount {
                chp_base += roll_1d12();
            }
           chp = chp_conadd + chp_base;
        };

        let cgrapple = ((cstr - 10) /2) + read_i32("Enter any miscellaneous or size modifiers to grapple: ");
        let cfort = read_i32("Please enter base fortitude save and any additional modifiers as an integer: ");
        let cref  = read_i32("Please enter base reflex save and any additional modifiers as an integer: ");
        let cwill = read_i32("Please enter base will save and any additional modifiers as an integer: ");
        let mut clspells: Vec<Spell_lvl> = Vec::new();
        //Attacks and weapons: 
                                let mut cweapons: Vec<Weapon> = Vec::new();

                                loop {
                                            println!("Please enter the name of each weapon.  If finished, type 'done'.");
                                             let mut name = String::new();
                                                io::stdin().read_line(&mut name).unwrap();
                                                let name = name.trim().to_string();

                                                if name.to_lowercase() == "done" {
                                                    if weapons.is_empty() == true {
                                                    let name = "None".to_string();
                                                    let attack_bonus = 0;
                                                    let damage = "-".to_string() ;
                                                    let critical = "-".to_string();
                                                    let dtype = "-".to_string();
                                                    let range = "-".to_string();
                                                    let category = "melee".to_string();
                                                    let notes = "-".to_string();
                                                    let weapon = Weapon {
                                                            name,
                                                            attack_bonus,
                                                            damage,
                                                            critical,
                                                            dtype,
                                                            range,
                                                            category,
                                                            notes,
                                                        };
                                                        cweapons.push(weapon);
                                                    }
                                                    break;
                                                }

                                                let attack_bonus = read_i32("Enter attack bonus:");
                                                let damage = read_string("Enter damage (example: 1d8+3):");
                                                let critical = read_string("Enter critical (example: 19-20/x2):");
                                                let dtype = read_string("Enter damage type: ");
                                                let range = read_string("Enter range:");
                                                let category = read_string("Enter category as 'melee', 'bow', 'thrown', 'ranged', or 'two handed'.  It will default to melee if invalid."); 
                                                let notes = read_string("Enter notes:");

                                                // This builds one Weapon object.
                                                let cweapon = Weapon {
                                                    name,
                                                            attack_bonus,
                                                            damage,
                                                            critical,
                                                            dtype,
                                                            range,
                                                            category,
                                                            notes,
                                                };

                                        // Add the weapon into the vector list.
                                        cweapons.push(cweapon);
                                    }

                                    if cweapons.is_empty() == true {

                                    let name = "None".to_string();
                                    let attack_bonus = 0;
                                    let damage = "-".to_string();
                                    let critical = "-".to_string();
                                    let dtype = "-".to_string();
                                    let range = "-".to_string();
                                    let category = "melee".to_string();
                                    let notes = "-".to_string();

                                    let weapon = Weapon {
                                    name,
                                    attack_bonus,
                                    damage,
                                    critical,
                                    dtype,
                                    range,
                                    category,
                                    notes,
                                    };

                                    cweapons.push(weapon);
                                    };

            //Skills for companions: 
            let mut ccraft_skills: Vec<String> = Vec::new();
            let mut cknow_skills: Vec<String> = Vec::new();
            let mut cprof_skills: Vec<String> = Vec::new();
            let mut cperf_skills: Vec<String> = Vec::new();

            let mut cskills: Vec<Skill> = Vec::new();

            println!("Please enter the ranks and any miscellaneous modifier for each skill.  If it doesn't have ranks in a skill, type '0'.");

            let comconskillname = "Concentration".to_string();
            let cconrank = read_i32("Enter Concentration skill ranks: ");
            let cconmisc = read_i32("Enter Concentration skill miscellaneous modifier: ");
            let ccon_mod = (ccon-10)/2;
            let ccon_skill = Skill {
                name : comconskillname,
                ranks : cconrank,
                ability : ccon_mod,
                misc_mod : cconmisc,
            };

            cskills.push(ccon_skill);

            //Strength skills
            for sstr in str_skills.iter() {

                let name = sstr.to_string();

                println!("Ranks for {}:", sstr);

                let ranks: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,   // break with value, NOT return
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                println!("Miscellaneous modifier for {}:", sstr);

                let misc_mod: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                let ability = (cstr - 10)/2;

                let cskill = Skill {
                    name,
                    ranks,
                    ability,
                    misc_mod,
                };

                cskills.push(cskill);
            }

            //Dex skills
            for sdex in dex_skills.iter() {

                let name = sdex.to_string();

                println!("Ranks for {}:", sdex);

                let ranks: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,   // break with value, NOT return
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                println!("Miscellaneous modifier for {}:", sdex);

                let misc_mod: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                let ability = (cdex - 10)/2;

                let cskill = Skill {
                    name,
                    ranks,
                    ability,
                    misc_mod,
                };

                cskills.push(cskill);
            }

            //Intelligence skills
            for sint in int_skills.iter() {

                let name = sint.to_string();

                println!("Ranks for {}:", sint);

                let ranks: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,   // break with value, NOT return
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                println!("Miscellaneous modifier for {}:", sint);

                let misc_mod: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                let ability = (cint - 10)/2;

                let cskill = Skill {
                    name,
                    ranks,
                    ability,
                    misc_mod,
                };

                cskills.push(cskill);
            }

            //Wisdom skills
            for swis in wis_skills.iter() {

                let name = swis.to_string();

                println!("Ranks for {}:", swis);

                let ranks: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,   // break with value, NOT return
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                println!("Miscellaneous modifier for {}:", swis);

                let misc_mod: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                let ability = (cwis - 10)/2;

                let cskill = Skill {
                    name,
                    ranks,
                    ability,
                    misc_mod,
                };

                cskills.push(cskill);
            }

            //Charisma skills
            for scha in cha_skills.iter() {

                let name = scha.to_string();

                println!("Ranks for {}:", scha);

                let ranks: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,   // break with value, NOT return
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                println!("Miscellaneous modifier for {}:", scha);

                let misc_mod: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                let ability = (ccha - 10)/2;

                let cskill = Skill {
                    name,
                    ranks,
                    ability,
                    misc_mod,
                };

                cskills.push(cskill);
            }

            //Craft skills
                loop {
                            println!("Please enter the name of the craft skill, such as 'woodworking.'  If finished, type 'done'.");
                             let mut key = String::new();
                                io::stdin().read_line(&mut key).unwrap();
                                let key = key.trim().to_string();

                                if key.to_lowercase() == "done" {
                                    break;
                                }
                                   let craft_name = format! ("Craft: ({})", key);
                                   let name = craft_name;

                                   ccraft_skills.push(name);
                }

            for scraft in ccraft_skills.iter() {

                let name = scraft.to_string();

                println!("Ranks for {}:", scraft);

                let ranks: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,   // break with value, NOT return
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                println!("Miscellaneous modifier for {}:", scraft);

                let misc_mod: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                let ability = (cint - 10)/2;

                let cskill = Skill {
                    name,
                    ranks,
                    ability,
                    misc_mod,
                };

                cskills.push(cskill);
            }

            //Knowledge skills
                loop {
                            println!("Please enter the name of the Knowledge skill, such as 'arcana.'  If finished, type 'done'.");
                             let mut key = String::new();
                                io::stdin().read_line(&mut key).unwrap();
                                let key = key.trim().to_string();

                                if key.to_lowercase() == "done" {
                                    break;
                                }
                                   let know_name = format! ("Knowledge: ({})", key);
                                   let name = know_name;

                                   cknow_skills.push(name);
                }

            for sknow in cknow_skills.iter() {

                let name = sknow.to_string();

                println!("Ranks for {}:", sknow);

                let ranks: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,   // break with value, NOT return
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                println!("Miscellaneous modifier for {}:", sknow);

                let misc_mod: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                let ability = (cint - 10)/2;

                let cskill = Skill {
                    name,
                    ranks,
                    ability,
                    misc_mod,
                };

                cskills.push(cskill);
            }

            //Profession skills
                loop {
                            println!("Please enter the name of the profession skill, such as 'sailor.'  If finished, type 'done'.");
                             let mut key = String::new();
                                io::stdin().read_line(&mut key).unwrap();
                                let key = key.trim().to_string();

                                if key.to_lowercase() == "done" {
                                    break;
                                }
                                   let prof_name = format! ("Profession: ({})", key);
                                   let name = prof_name;

                                   cprof_skills.push(name);
                }

            for sprof in cprof_skills.iter() {

                let name = sprof.to_string();

                println!("Ranks for {}:", sprof);

                let ranks: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,   // break with value, NOT return
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                println!("Miscellaneous modifier for {}:", sprof);

                let misc_mod: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                let ability = (cwis - 10)/2;

                let cskill = Skill {
                    name,
                    ranks,
                    ability,
                    misc_mod,
                };

                cskills.push(cskill);
            }


            //Perform skills
                loop {
                            println!("Please enter the name of the perform skill, such as 'wind instrument.'  If finished, type 'done'.");
                             let mut key = String::new();
                                io::stdin().read_line(&mut key).unwrap();
                                let key = key.trim().to_string();

                                if key.to_lowercase() == "done" {
                                    break;
                                }
                                   let perf_name = format! ("Perform: ({})", key);
                                   let name = perf_name;

                                   cperf_skills.push(name);
                }

            for sperf in cperf_skills.iter() {

                let name = sperf.to_string();

                println!("Ranks for {}:", sperf);

                let ranks: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,   // break with value, NOT return
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                println!("Miscellaneous modifier for {}:", sperf);

                let misc_mod: i32 = loop {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();

                    match input.trim().parse::<i32>() {
                        Ok(val) => break val,
                        Err(_) => println!("Invalid number, try again."),
                    }
                };

                let ability = (ccha - 10)/2;

                let cskill = Skill {
                    name,
                    ranks,
                    ability,
                    misc_mod,
                };

                cskills.push(cskill);
            }

        let mut cfeats : Vec<String> = Vec::new();
            loop {
                println!("Please enter each of the creature's feats, class features, or racial abilities with any desired information about it.  If finished, type 'done'.");
                 let mut cfeat = String::new();
                    io::stdin().read_line(&mut cfeat).unwrap();
                    let cfeat = cfeat.trim().to_string();

                    if cfeat.to_lowercase() == "done" {
                        break;
                    }
                       cfeats.push(cfeat);
                };

        println!("Does your companion have any type of spells, rage, turn/rebuke, or access to domains?");
        io::stdin()
                .read_line(&mut cui_magicchoice)
                .expect("Failed to read magic choice");
                if cui_magicchoice.trim().to_lowercase().as_str().contains("yes") {
                    println!("Does your companion have access to cleric domains?");
                    io::stdin()
                        .read_line(&mut cui_domainchoice)
                        .expect("Failed to read domain choice");
                    if cui_domainchoice.trim().to_lowercase().as_str().contains("yes") {
                    cdomain1n = read_string("Please enter the first domain name: ");
                    cdomain1d = read_string("Please enter the first domain power: ");
                    cdomain2n = read_string("Please enter the second domain name: ");
                    cdomain2d = read_string("Please enter the second domain power: ");
                    };
                    println!("Does your companion have access to a wizard specialty?");
                    io::stdin()
                        .read_line(&mut cui_specialtychoice)
                        .expect("Failed to read specialty choice");
                    if cui_specialtychoice.trim().to_lowercase().as_str().contains("yes") {
                    cspecialty = read_string("Please enter specialty: ");
                    };
                    println!("Does your companion have a forbidden school of magic?");
                    io::stdin()
                        .read_line(&mut cui_prohibitedchoice)
                        .expect("Failed to read prohibited choice");
                    if cui_prohibitedchoice.trim().to_lowercase().as_str().contains("yes") {
                    cprohibited = read_string("Please enter prohibited school: ");
                    };
                    sfc = read_i32("Please enter spell failure chance as a whole number without the percent sign:");
                    //Spells are listed and spell level details are collected:
                    println!("Does your companion have access to spells?");
                    io::stdin()
                        .read_line(&mut cui_spellchoice)
                        .expect("Failed to read spell choice");
                                   // Each companion owns its own spell list.
                                    // --------------------------------------------------

                                    if cui_spellchoice.trim().to_lowercase().contains("yes") {

                                        println!("For each spell level, enter spells known, save DC, spells per-day, and any bonus spells:");

                                        for levels in &LEVEL_NAMES {

                                            println!("Do you have any {}? Type 'done' when finished.", levels);

                                            let mut lvlchoice = String::new();
                                            io::stdin().read_line(&mut lvlchoice).unwrap();
                                            let lvlchoice = lvlchoice.trim().to_lowercase();

                                            if lvlchoice == "done" {
                                                break;
                                            }

                                            if lvlchoice == "yes" {

                                                let known = read_i32("Enter number known: ");
                                                let dc    = read_i32("Enter save DC: ");
                                                let pd    = read_i32("Enter number per day: ");
                                                let bonus = read_i32("Enter bonus spells: ");

                                                let mut lspells: Vec<String> = Vec::new();

                                                loop {
                                                    println!("Enter spell name or 'done':");

                                                    let mut spellk = String::new();
                                                    io::stdin().read_line(&mut spellk).unwrap();
                                                    let spellk = spellk.trim().to_string();

                                                    if spellk.to_lowercase() == "done" {
                                                        break;
                                                    }

                                                    lspells.push(spellk);
                                                }

                                                let spell_lvl = Spell_lvl {
                                                    known,
                                                    dc,
                                                    pd,
                                                    bonus,
                                                    lspells,
                                                };

                                                clspells.push(spell_lvl);
                                            }
                                        }
                                    }

                    println!("Does your companion have access to rage?");
                    io::stdin()
                        .read_line(&mut ui_ragechoice)
                        .expect("Failed to read rage choice");
                    if ui_ragechoice.trim().to_lowercase().as_str().contains("yes") {
                    let ragepd = read_i32("Please enter rages per day: ");
                    let ragedur =  read_i32("Please enter rage duration: ");
                    let ragestr =  read_i32("Please enter rage strength/constitution bonus: ");
                    let ragewill =  read_i32("Please enter rage bonus to Will saves: ");
                    let rageac =  read_i32("Please enter rage AC penalty: ");
                    crage = vec![ragepd, ragedur,ragestr,ragewill,rageac];
                    };
                    println!("Does your companion have access to turn/rebuke undead?");
                    io::stdin()
                        .read_line(&mut ui_turnchoice)
                        .expect("Failed to read turn/rebuke choice");
                    if ui_turnchoice.trim().to_lowercase().as_str().contains("yes") {
                    let turn1 = read_i32("Please enter any bonus turning attempts per day: "); 
                    let turn2 = read_i32("Please enter any miscellaneous turning check bonus: "); 
                    let turn3 = read_i32("Please enter any miscellaneous bonus to turning damage: "); 
                    let turn4 = read_i32("Please enter relevant level for turn/rebuke: "); 
                    cturn = vec![turn1, turn2, turn3, turn4];
                    cturnpd = 3 + cha_mod + cturn[0];
                    cturncmod = cha_mod + cturn[1];
                    cturndam = cturn[3] + cha_mod + cturn[2];
                    };
                };
        let ctricks = read_string("Enter any tricks the creature knows: ");
        let cdesc = read_string("Enter a brief description of the creature: ");

        let companion = Companion {
                    cname,
                    ctype,
                    cstr,
                    cdex,
                    ccon,
                    cint,
                    cwis,
                    ccha,
                    cinit,
                    cspeed,
                    csize,
                    cnat,
                    cacmisc,
                    cac,
                    ctouch,
                    cff,
                    chp,
                    cgrapple,
                    cfort,
                    cref,
                    cwill,
                    cweapons,
                    cskills,
                    cfeats,
                    ctricks,
                    cdesc,
                    clspells,
        };
        companions.push(companion);
        println!("End of companion section, on to next companion or returning to character.");

    };
    };


//Feats, racial traits, and class features:

let mut feats : Vec<String> = Vec::new();
loop {
                println!("Please enter each feat, class feature, or racial ability with any desired information about it.  If finished, type 'done'.");
                 let mut feat = String::new();
                    io::stdin().read_line(&mut feat).unwrap();
                    let feat = feat.trim().to_string();

                    if feat.to_lowercase() == "done" {
                        break;
                    }
                       feats.push(feat);
    };

//Equipment: 

    let mut equipment : Vec<String> = Vec::new();
    loop {
                println!("Please enter any equipment and any desired information about it.  If finished, type 'done'.");
                 let mut stuff = String::new();
                    io::stdin().read_line(&mut stuff).unwrap();
                    let stuff = stuff.trim().to_string();

                    if stuff.to_lowercase() == "done" {
                        break;
                    }
                       equipment.push(stuff);
    };

//Generate Scratch sheet: 
/*
if ui.button("Generate Sheet").clicked() {
    //Create complex strings first
    */
    let mut full_name = if ui_alias.is_empty() {
    character_name.clone()
    } else {
    format!("{} ({})", character_name, ui_alias)
    };
    if ui_virtue.is_empty() {
     } else {
       full_name.push_str(&format!("     Virtue: {} ", ui_virtue));
     };
      if ui_vice.is_empty() {
     } else {
       full_name.push_str(&format!("     Vice: {}", ui_vice));
     };
     full_name.push_str("\n");
     if ui_player_name.is_empty() {
     } else {
       full_name.push_str(&format!("Player: {}    ", ui_player_name));
     }; 
    full_name.push_str(&format!("Species: {}     Size: {}     Gender: {}", species, ui_size, gender));
    let mut weight_app = String::new();
    if ui_appearance.is_empty() {
        weight_app = weight;
     } else {
       weight_app = format!("{}     Appearance: {}", weight, ui_appearance);
     };
    let mut back_theme = String::new();
    if ui_theme_song.is_empty() {
        back_theme = backstory;
    } else {
        back_theme = format!("{}\nTheme Song: {}", backstory, ui_theme_song);
    };
    let mut speed_list = String::new();
    if speed_choice.trim().to_lowercase().as_str().contains("yes") {
         for (speed, value) in &speeds {
            speed_list.push_str(&format!("\n{} : {}ft. ", speed, value));
         }
    } else {
            speed_list.push_str(&format!("\nSpeed: {} ft.", final_speed));
    };
    let mut init = String::new();
    if feats.iter().any(|f| f.to_ascii_lowercase().contains("improved init")) {
        init = (dex_mod + 4).to_string();
    } else {
        init = dex_mod.to_string();
    };

    let mut weapons_full_list = String::new();
    for w in weapons.iter() {
     
    let cat = w.category.to_lowercase();

    let mut total = 0;
    if species == "Halfling" && cat.contains("throw") { total += 1};
    total =
        if cat.contains("mel") {
            w.attack_bonus + str_mod + bab
        }
        else if cat.contains("ran") {
            w.attack_bonus + dex_mod + bab
        }
        else if cat.contains("bow") {
            w.attack_bonus + dex_mod + bab
        }
        else if cat.contains("throw") {
            w.attack_bonus + dex_mod + bab
        }
        else if cat.contains("two") {
            w.attack_bonus + str_mod + bab
        }
         else {
            // fallback
            w.attack_bonus + str_mod + bab
        };
        
        let strhalf = str_mod/2;

        let dmgadd =
        if cat.contains("mel") {
            w.attack_bonus + str_mod
        }
        else if cat.contains("ran") {
            w.attack_bonus
        }
        else if cat.contains("bow") {
            w.attack_bonus
        }
        else if cat.contains("throw") {
            w.attack_bonus + str_mod
        }
        else if cat.contains("two") {
            w.attack_bonus + str_mod + strhalf
        }
         else {
            // fallback
            w.attack_bonus
        };

        weapons_full_list.push_str(&format!(
            "{}: +{} ({}) {}+{}  {} {} {}ft. Notes: {}\n",
            w.name,
            total,
            w.attack_bonus,
            w.damage,
            dmgadd,
            w.critical,
            w.dtype,
            w.range,
            w.notes
        ));
    }
    //Attacks:
    let mut bab_print = bab;
    let mut magic_block = String::new();
     if ui_magicchoice.trim().to_lowercase().as_str().contains("yes") {
         if ui_domainchoice.trim().to_lowercase().as_str().contains("yes") {
              magic_block.push_str("Domains:\n");
              magic_block.push_str(&format!("{}: {}\n", domain1n, domain1d));
              magic_block.push_str(&format!("{}: {}\n", domain2n, domain2d));
                    };
         if ui_specialtychoice.trim().to_lowercase().as_str().contains("yes") {
              magic_block.push_str(&format!("Specialty: {}     ", specialty ));
                    };
         if ui_prohibitedchoice.trim().to_lowercase().as_str().contains("yes") {
              magic_block.push_str(&format!("Prohibited School: {}\n", prohibited ));
                    };
         magic_block.push_str(&format!("Spell Failure Chance: {}%", sfc));
         if ui_spellchoice.trim().to_lowercase().as_str().contains("yes") {
              magic_block.push_str("Spells:\n");
                for (lvl, details) in spells.iter().enumerate() {

                        if lvl < LEVEL_NAMES.len() {
                            magic_block.push_str(&format!("{}:\n", LEVEL_NAMES[lvl]));
                        }

                        magic_block.push_str(&format!(
                            " Known:{}  DC:{}  Per Day:{}  Bonus:{}\n",
                            details.known,
                            details.dc,
                            details.pd,
                            details.bonus
                        ));

                        for spell in &details.lspells {
                            magic_block.push_str(&format!("{}, ", spell));
                        }

                        magic_block.push_str(" ");
                }
                magic_block.push_str("\n")
             };
         if ui_ragechoice.trim().to_lowercase().as_str().contains("yes") {
              magic_block.push_str(&format!("Rage: {}/{} per day, Duration: {}, Str/Con Bonus: +{}, Will Bonus: {}, AC Penalty: {}\n", rage[0], rage[0], rage[1], rage[2], rage[3], rage[4] ));
              magic_block.push_str(&format!("Rounds elapsed: 0\n"))
                    };
         if ui_turnchoice.trim().to_lowercase().as_str().contains("yes") {
            match alignment.trim().to_lowercase().as_str() {
                "le" | "ne" | "ce" => magic_block.push_str("Rebuke: "),
                "lg" | "ng" | "cg" => magic_block.push_str("Turn: "),
                _ => magic_block.push_str("Turn/ Rebuke: "),
            };  
            magic_block.push_str(&format!("{}/{} per day, +{} Turning Check, 2d6+{} damage\n", turnpd, turnpd, turncmod, turndam ));
                    };
    };


    //Push to scratch_string and format
    scratch_string1.push_str(&format!("Character Sheet: \nNOTES: {}\n", major_notes));
    scratch_string2.push_str(&format!("Name: {}\n", full_name));
    scratch_string3.push_str(&format!("Class: {}  Level: {}  Alignment: {}  Deity: {}\n", class, level, alignment, diety));
    scratch_string4.push_str(&format!("Height: {}    Weight: {}\n", height, weight));
    if ui_title.is_empty() {
    } else {
       scratch_string5.push_str(&ui_title);
    };
    scratch_string6.push_str(&format!("Backstory: {}\n", back_theme));
    if ui_exp_total.is_empty() {
    } else {
       scratch_string7.push_str(&format!("EXP: {}\n", ui_exp_total));
    };
    scratch_string8.push_str(&format!("Description: {}\n Age: {} (Birthday: {})\nMotives: {}\nLanguages: {}\n", description, age, birthday, motives, languages));
    scratch_string9.push_str(&format!("Minor Notes: {}\n", m_notes));
    scratch_string10.push_str("Stats:\n");
    scratch_string11.push_str(&format!("STR: {} | {} | INT: {} | {}\nDEX: {} | {} | WIS: {} | {}\nCON: {} | {} | CHA: {} | {}\n", strength, str_mod, intelligence, int_mod, dexterity, dex_mod, wisdom, wis_mod, constitution, con_mod, charisma, cha_mod));
    scratch_string12.push_str(&format!("HP: {0} / {}\nAC: {1}", hp, ac));
    scratch_string13.push_str(&format!("[AC = 10 + armor: {} + shield: {} + Dex: {} + Size: {} + Nat: {} + Deflection: {} + Misc: {}]", armor[0], shield[0], acdex, size_ac_mod, nat, deflect, misc));
    scratch_string13.push_str(&format!("\nTouch: {}     Flat-Footed: {}", touch_ac, ff_ac));
    if ui_armor_choice.trim().to_lowercase().as_str().contains("yes") {
        scratch_string13.push_str(&format!("\nArmor worn: {}  Bonus: {} Max Dex: {}  ACP: {}   Weight: {}  ", armor_name, armor[0], armor[1], armor[2], armor[3]));
    };

    if ui_shield_choice.trim().to_lowercase().as_str().contains("yes") {
        scratch_string13.push_str(&format!("\nShield carried: {}  Bonus: {} Max Dex: {}  ACP: {}   Weight: {}  ", shield_name, shield[0], shield[1], shield[2], shield[3]));
    };
    scratch_string13.push_str(&format!("{}          Initiative: {}\n", speed_list, init));
    scratch_string13.push_str(&format!("Damage Reduction: {}\nResistances/Immunities: {}\n", damred, resistances));
    scratch_string14.push_str("Attacks:\n");
    scratch_string15.push_str("     Weapon           Attack Bonus  Damage    Critical   Type  Range  Notes:\n");
    scratch_string16.push_str(&format!("{}", weapons_full_list));
    scratch_string17.push_str(&format!("Base Attack Bonus: {}\n", bab_print));
    while bab_print > 5 {
        scratch_string18.push_str(&format!("+{}/", bab_print));
        bab_print = bab_print - 5;
    };
    scratch_string18.push_str(&format!("{}\n", bab_print));
    scratch_string19.push_str(&format!("Grapple: {} = {} + {} + {} + {}", grapple, bab, str_mod, size_grapple_mod, misc_grapple)); //Add the modifiers and values
    scratch_string20.push_str(&format!("\nSaves:\n"));
    scratch_string21.push_str(&format!("Fortitude: {} = {} + {} + {} + {} + (Add temp modifiers here when needed)\n", save_total[0], base_saves[0], con_mod, save_magic[0], save_misc[0]));
    scratch_string21.push_str(&format!("Reflex: {} = {} + {} + {} + {} + (Add temp modifiers here when needed)\n", save_total[1], base_saves[1], dex_mod, save_magic[1], save_misc[1]));
    scratch_string21.push_str(&format!("Will: {} = {} + {} + {} + {} + (Add temp modifiers here when needed)\n", save_total[2], base_saves[2], wis_mod, save_magic[2], save_misc[2]));
    scratch_string22.push_str("\n \n Skills: \n");
    for s in skills.iter() {

        let total = s.ranks + s.ability + s.misc_mod;

        scratch_string23.push_str(&format!(
            "{}: +{} = {} + {} + {}\n",
            s.name,
            total,
            s.ranks,
            s.ability,
            s.misc_mod,
        ));
    };

    scratch_string24.push_str("Magic:\n");
    scratch_string25.push_str(&format!("{}\n", magic_block));
    if ui_companionchoice.trim().to_lowercase().as_str().contains("yes") {
        println!("Companion, Familiar, or Cohort: ");
        for c in companions.iter() {
            let cdex_mod = (c.cdex - 10)/2;
            scratch_string26.push_str(&format!(
            "Name: {}   Creature Type: {}\n
            STR: {} DEX: {} CON: {} INT: {} WIS: {} CHA: {}\n
            Initiative: {}  Speed: {}  AC: {} = 10 + Dex mod: {} + Size: {} + Nat: {} + Misc. {}   
            Touch: {}   FF: {}\n
            HP: {}/{}   Grapple: {}\n
            FORT: {}\n REF: {}\n WILL: {}\n
            Attacks:\n  Weapon      Attack Bonus    Damage  Critical  Type  Range  Notes: \n",
            c.cname,
            c.ctype,
            c.cstr,
            c.cdex,
            c.ccon,
            c.cint,
            c.cwis,
            c.ccha,
            c.cinit,
            c.cspeed,
            c.cac,
            cdex_mod,
            c.csize,
            c.cnat,
            c.cacmisc,
            c.ctouch,
            c.cff,
            c.chp,
            c.chp,
            c.cgrapple,
            c.cfort,
            c.cref,
            c.cwill));
            scratch_string26.push_str("\nAttacks:\n");
            scratch_string26.push_str(&format!("     Weapon           Attack Bonus  Damage    Critical   Type  Range  Notes:\n"));
            for w in c.cweapons.iter() {
     
                let cat = w.category.to_lowercase();

                let total =
                    if cat.contains("mel") {
                        w.attack_bonus + str_mod + bab
                    }
                    else if cat.contains("ran") {
                        w.attack_bonus + dex_mod + bab
                    }
                    else if cat.contains("bow") {
                        w.attack_bonus + dex_mod + bab
                    }
                    else if cat.contains("throw") {
                        w.attack_bonus + dex_mod + bab
                    }
                    else if cat.contains("two") {
                        w.attack_bonus + str_mod + bab
                    }
                     else {
                        // fallback
                        w.attack_bonus + str_mod + bab
                    };
        
                    let strhalf = str_mod/2;

                    let dmgadd =
                    if cat.contains("mel") {
                        w.attack_bonus + str_mod
                    }
                    else if cat.contains("ran") {
                        w.attack_bonus
                    }
                    else if cat.contains("bow") {
                        w.attack_bonus
                    }
                    else if cat.contains("throw") {
                        w.attack_bonus + str_mod
                    }
                    else if cat.contains("two") {
                        w.attack_bonus + str_mod + strhalf
                    }
                     else {
                        // fallback
                        w.attack_bonus
                    };

                    println!(
                        "{}: +{} ({}) {}+{}  {} {} {}ft. Notes: {}\n",
                        w.name,
                        total,
                        w.attack_bonus,
                        w.damage,
                        dmgadd,
                        w.critical,
                        w.dtype,
                        w.range,
                        w.notes
                    );
            };
            println!("Skills: ");
            for s in c.cskills.iter() {
                let total = s.ranks + s.ability + s.misc_mod;
                scratch_string26.push_str(&format!(
                    "{}: +{} = {} + {} + {}\n",
                    s.name,
                    total,
                    s.ranks,
                    s.ability,
                    s.misc_mod,
                ));
            };
            scratch_string26.push_str(&format!("Feats, Racial Traits, and Class Features:\n"));
            for feat in &c.cfeats {
            scratch_string26.push_str(&format!("-{}\n", feat));
            };
            scratch_string26.push_str(&format!("Tricks: {}\n",c.ctricks));
            scratch_string26.push_str(&format!("Description: {}\n",c.cdesc));
            scratch_string26.push_str("Spells:\n");
                        for (lvl, block) in c.clspells.iter().enumerate() {

                            // -------- LEVEL HEADER ----------
                            if lvl < LEVEL_NAMES.len() {
                                scratch_string26.push_str(&format!("{}:", LEVEL_NAMES[lvl]));
                            }

                            // -------- CORE STATS ----------
                            scratch_string26.push_str(&format!(
                                "Known:{}  DC:{}  Per Day:{}  Bonus:{}\n",
                                block.known,
                                block.dc,
                                block.pd,
                                block.bonus
                            ));

                            // -------- SPELL NAMES ----------
                            if block.lspells.is_empty() {
                                scratch_string26.push_str(&format!("No spells listed.\n"));
                            } else {
                                scratch_string26.push_str(&format!("Spell List:\n"));
                                for spell in &block.lspells {
                                    scratch_string26.push_str(&format!("{}, ", spell));
                                }
                                scratch_string26.push_str(" ");
                            }
                        };
                scratch_string26.push_str("\n");
        };
   
    };

    scratch_string27.push_str("Feats, Racial Traits, and Class Features:\n");
     for feat in &feats {
            scratch_string28.push_str(&format!("-{}\n", feat));
         }
    scratch_string29.push_str("Equipment:\n");
    for stuff in &equipment {
            scratch_string30.push_str(&format!("-{}\n", stuff));
    }/*
};
*/
    //Printing files:
/*
if ui.button("Download Sheet as .txt").clicked() {
    let mut dndcstxtfile = File::create(file_path)?;
                        dndcstxtfile.write_all(
                        //write scratch string
                        )?;
                        println!("Successfully wrote txt file.");
                        Ok(())
    //variable list
};

if ui.button("Download Sheet as .doc").clicked() {
    let mut dndcstxtfile = File::create(file_path)?;
                        dndcstxtfile.write_all(
                        //write scratch string
                        )?;
                        println!("Successfully wrote txt file.");
                        Ok(())
    //variable list
};

if ui.button("Print Sheet in Window").clicked() {
    //Add print text here
};
*/

print!("{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}",scratch_string1,scratch_string2,scratch_string3,scratch_string4,scratch_string5,scratch_string6,scratch_string7,scratch_string8,scratch_string9,scratch_string10,scratch_string11,scratch_string12,scratch_string13, scratch_string14,scratch_string15,scratch_string16,scratch_string17,scratch_string18,scratch_string19,scratch_string20,scratch_string21,scratch_string22,scratch_string23,scratch_string24,scratch_string25,scratch_string26,scratch_string27,scratch_string28,scratch_string29,scratch_string30);
print!("{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}",auto_string1,auto_string2,auto_string3,auto_string4,auto_string5,auto_string6,auto_string7,auto_string8,auto_string9,auto_string10,auto_string11,auto_string12,auto_string13, auto_string14,auto_string15,auto_string16,auto_string17,auto_string18,auto_string19,auto_string20,auto_string21,auto_string22,auto_string23,auto_string24,auto_string25,auto_string26,auto_string27,auto_string28,auto_string29,auto_string30);

//Old sample file creation code for future reference and to show changes
   /* let file_path = "detailed_output.txt";
    let content = "Writing line by line.";
    
    // 1. Create a file (or truncate an existing one)
    let mut file = File::create(file_path)?;

    // 2. Write content to the file
    // Content must be converted to bytes using .as_bytes()
    file.write_all(content.as_bytes())?;
    
    // 3. (Optional) You can write using the write! or writeln! macros
    writeln!(&mut file, "\nAdding another line with a macro.")?;

    // The file is automatically closed when the `file` variable goes out of scope.
    println!("Successfully wrote to {}", file_path);
    Ok(()) */

    //Add a match?  Or something else to ask user if they want a text file, .docx, or command prompt output.
    //Depending on answer, output as specificed.  Allow for 1-3 choices and all.

    println!("\n");
    println!("If desired, here are the size effects: ");
    println!("--- SIZE EFFECTS (D&D 3.5) ---");
    println!("Attack Modifier: {}", size_attack_mod);
    println!("Armor Class Modifier: {}", size_ac_mod);
    println!("Grapple Modifier: {}", size_grapple_mod);
    println!("Space: {} ft", space_ft);
    println!("Reach: {} ft", reach_ft);
    println!("Base Speed: {} ft", base_speed);
    println!("Final Speed: {} ft", final_speed);
    
//Clear Sheet: 
/*
if ui.button("Clear Sheet").clicked() {
    //variable list or is there a faster way?
};
*/
*/
}