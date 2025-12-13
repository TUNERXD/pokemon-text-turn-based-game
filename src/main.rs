use std::io::{stdout, Write};
use std::thread;
use std::time::{Duration};
use rand::Rng;
use crossterm::style::{Stylize, Color};

const TYPE_EFFECTIVENESS: [[f32; 17]; 17] = [
    // Normal attacking
    [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.5, 0.0, 1.0, 0.5, 1.0],
    // Fire attacking  
    [1.0, 0.5, 0.5, 2.0, 1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 0.5, 1.0, 0.5, 2.0, 1.0],
    // Water attacking
    [1.0, 2.0, 0.5, 0.5, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0, 0.5, 1.0, 1.0],
    // Grass attacking
    [1.0, 0.5, 2.0, 0.5, 1.0, 1.0, 1.0, 0.5, 2.0, 0.5, 1.0, 0.5, 2.0, 1.0, 0.5, 0.5, 1.0],
    // Electric attacking
    [1.0, 1.0, 2.0, 0.5, 0.5, 1.0, 1.0, 1.0, 0.0, 2.0, 1.0, 1.0, 1.0, 1.0, 0.5, 1.0, 1.0],
    // Ice attacking
    [1.0, 0.5, 0.5, 2.0, 1.0, 0.5, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0, 2.0, 0.5, 1.0],
    // Fighting attacking
    [2.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 0.5, 1.0, 0.5, 0.5, 0.5, 2.0, 0.0, 1.0, 2.0, 0.5],
    // Poison attacking
    [1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0, 0.5, 0.5, 1.0, 1.0, 1.0, 0.5, 0.5, 1.0, 0.0, 2.0],
    // Ground attacking
    [1.0, 2.0, 1.0, 0.5, 2.0, 1.0, 1.0, 2.0, 1.0, 0.0, 1.0, 0.5, 2.0, 1.0, 1.0, 2.0, 1.0],
    // Flying attacking
    [1.0, 1.0, 1.0, 2.0, 0.5, 1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 2.0, 0.5, 1.0, 1.0, 0.5, 1.0],
    // Psychic attacking
    [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 0.5, 1.0, 1.0, 1.0, 1.0, 0.5, 1.0],
    // Bug attacking
    [1.0, 0.5, 1.0, 2.0, 1.0, 1.0, 0.5, 0.5, 1.0, 0.5, 2.0, 1.0, 1.0, 0.5, 1.0, 0.5, 0.5],
    // Rock attacking
    [1.0, 2.0, 1.0, 1.0, 1.0, 2.0, 0.5, 1.0, 0.5, 2.0, 1.0, 2.0, 1.0, 1.0, 1.0, 0.5, 1.0],
    // Ghost attacking
    [0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0],
    // Dragon attacking
    [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 0.5, 0.0],
    // Steel attacking
    [1.0, 0.5, 0.5, 1.0, 0.5, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 0.5, 2.0],
    // Fairy attacking
    [1.0, 0.5, 1.0, 1.0, 1.0, 1.0, 2.0, 0.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 0.5, 1.0]
];

#[derive(Debug, Clone, Copy)]
enum PType { // Pokemon Types
    Normal, Fire, Water, Grass, Electric, Ice, Fighting, Poison, Ground, Flying, Psychic, Bug, Rock, Ghost, Dragon, Steel, Fairy,
}

struct Pokemon {
    name: String,
    max_hp: i32,
    hp: i32,
    atk_dmg: u16,
    alive: bool,
    pokemon_type: (PType, usize),
}

impl Pokemon {

    fn new(name: String, max_hp: i32, atk_dmg: u16, pokemon_type: (PType, usize)) -> Self {
        Pokemon { name, max_hp, atk_dmg, hp:max_hp, alive: true, pokemon_type}
    }

    fn random_type() -> (PType, usize) {
        let roll = rand::rng().random_range(0..17);
        match roll {
            0 => (PType::Normal, 0), 1 => (PType::Fire, 1), 2 => (PType::Water, 2), 3 => (PType::Grass, 3),
            4 => (PType::Electric, 4), 5 => (PType::Ice, 5), 6 => (PType::Fighting, 6), 7 => (PType::Poison, 7),
            8 => (PType::Ground, 8), 9 => (PType::Flying, 9), 10 => (PType::Psychic, 10), 11 => (PType::Bug, 11),
            12 => (PType::Rock, 12), 13 => (PType::Ghost, 13), 14 => (PType::Dragon, 14), 15 => (PType::Steel, 15),
            _ => (PType::Fairy, 16),
        }
    }

    fn random_name(pkm_type: &PType, difficulty: u16) -> String { // random name from pokemon type and difficulty and change name color
        let names = match pkm_type {
            PType::Normal => vec!["Ditto", "Meowth", "Rattata", "Eevee", "Lickitung", "Raticate", "Persian", "Porygon", "Kangaskhan", "Tauros", "Chansey", "Snorlax"].iter().map(|name| name.white().bold()).collect::<Vec<_>>(),
            PType::Fire => vec!["Charmander", "Vulpix", "Charmeleon", "Ponyta", "Growlithe", "Magmar", "Rapidash", "Ninetales", "Flareon", "Arcanine", "Charizard", "Moltres"].iter().map(|name| name.red().bold()).collect::<Vec<_>>(),
            PType::Water => vec!["Magikarp", "Horsea", "Squirtle", "Psyduck", "Staryu", "Krabby", "Goldeen", "Wartortle", "Seadra", "Golduck", "Kingler", "Seaking", "Vaporeon", "Starmie", "Blastoise"].iter().map(|name| name.dark_cyan().bold()).collect::<Vec<_>>(),
            PType::Grass => vec!["Oddish", "Bulbasaur", "Bellsprout", "Exeggcute", "Gloom", "Ivysaur", "Weepinbell", "Venusaur", "Vileplume", "Victreebel", "Exeggutor"].iter().map(|name| name.green().bold()).collect::<Vec<_>>(),
            PType::Electric => vec!["Magnemite", "Pikachu", "Voltorb", "Magneton", "Electrode", "Raichu", "Electabuzz", "Jolteon", "Zapdos"].iter().map(|name| name.yellow().bold()).collect::<Vec<_>>(),
            PType::Ice => vec!["Dewgong", "Cloyster", "Lapras", "Articuno"].iter().map(|name| name.cyan().bold()).collect::<Vec<_>>(),
            PType::Fighting => vec!["Mankey", "Machop", "Primeape", "Machoke", "Hitmonlee", "Hitmonchan", "Poliwrath", "Machamp"].iter().map(|name| name.dark_red().bold()).collect::<Vec<_>>(),
            PType::Poison => vec!["Nidoran♀", "Nidoran♂", "Ekans", "Grimer", "Koffing", "Nidorina", "Nidorino", "Arbok", "Gloom", "Oddish", "Weezing", "Muk", "Nidoqueen", "Nidoking"].iter().map(|name| name.magenta().bold()).collect::<Vec<_>>(),
            PType::Ground => vec!["Diglett", "Sandshrew", "Cubone", "Geodude", "Dugtrio", "Sandslash", "Marowak", "Graveler", "Rhyhorn", "Onix", "Golem", "Rhydon"].iter().map(|name| name.with(Color::Rgb { r: 255, g: 222, b: 112 }).bold()).collect::<Vec<_>>(),
            PType::Flying => vec!["Pidgey", "Spearow", "Zubat", "Doduo", "Pidgeotto", "Fearow", "Farfetch'd", "Golbat", "Dodrio", "Pidgeot", "Aerodactyl"].iter().map(|name| name.cyan().bold()).collect::<Vec<_>>(),
            PType::Psychic => vec!["Abra", "Slowpoke", "Drowzee", "Kadabra", "Slowbro", "Hypno", "Mr. Mime", "Jynx", "Alakazam", "Mewtwo"].iter().map(|name| name.magenta().bold()).collect::<Vec<_>>(),
            PType::Bug => vec!["Caterpie", "Weedle", "Metapod", "Kakuna", "Paras", "Venonat", "Butterfree", "Beedrill", "Parasect", "Venomoth", "Scyther", "Pinsir"].iter().map(|name| name.green().bold()).collect::<Vec<_>>(),
            PType::Rock => vec!["Geodude", "Omanyte", "Kabuto", "Graveler", "Onix", "Omastar", "Kabutops", "Golem"].iter().map(|name| name.dark_grey().bold()).collect::<Vec<_>>(),
            PType::Ghost => vec!["Gastly", "Haunter", "Gengar"].iter().map(|name| name.dark_magenta().bold()).collect::<Vec<_>>(),
            PType::Dragon => vec!["Dratini", "Dragonair", "Dragonite"].iter().map(|name| name.blue().bold()).collect::<Vec<_>>(),
            PType::Steel => vec!["Magnemite", "Magneton", "Magneton"].iter().map(|name| name.grey().bold()).collect::<Vec<_>>(),
            PType::Fairy => vec!["Jigglypuff", "Clefairy", "Wigglytuff", "Clefable"].iter().map(|name| name.with(Color::Rgb { r: 255, g: 192, b: 203 }).bold()).collect::<Vec<_>>(),
        };
        let random_index = match difficulty { // Strong pokemon names are later in the vector
            2 => rand::rng().random_range((names.len()/3)..names.len()-1),
            3 => rand::rng().random_range((names.len()/2)..names.len()),
            _ => rand::rng().random_range(0..names.len()-2), // limit not reaching the last 2 names
        };
        names[random_index].to_string()
    }
}

struct Bag { pokeballs: u16, potions: u16 }

impl Bag {
    fn new() -> Self { Bag { pokeballs:0, potions: 0, } } // initialize bag

    fn print_bag(&self) {
        println!("<==== Bag =====>");
        println!("1) Pokeballs: {}", self.pokeballs);
        println!("2) Potions: {}", self.potions);
        println!("<==============>");
    }

    fn potion(&mut self, pokemon: &mut Pokemon, enemy: bool) { // Supports Both Player's pokemon and Enemy's pokemon
        if self.potions <= 0 && !enemy { // for enemy random healing
            self.potions = 0;
            println!("You don't have enough potion"); sleep();
        }
        else {
            if pokemon.hp == pokemon.max_hp {
                println!("Hp already Full"); sleep();
            }
            else {
                if !enemy { self.potions -= 1;} // if not enemy that is doing the healing then don't reduce potion
                pokemon.hp += 80;
                if pokemon.hp > pokemon.max_hp {
                    pokemon.hp = pokemon.max_hp;
                }
                println!("{} was {} by {}", pokemon.name, "Healed".green().bold(), "80 HP".green().bold()); sleep();
            }
        }
    }

    fn pokeball(&mut self, wild_pokemon: &mut Vec<Pokemon>, index: usize, player_team: &mut Vec<Pokemon>, difficulty: u16) -> bool {
        let mut chance = 35; // base catch chance
        let multiplier = 1.0 - (difficulty as f32 / 10.0); // multiplier based on difficulty
        let hp_percent = (wild_pokemon[index].hp * 100 / wild_pokemon[index].max_hp) as u16; // increase catch chance based on how low HP
        if hp_percent <= 15 { chance = (chance as f32 * 4.0 * multiplier) as u16; }
        else if hp_percent <= 40 { chance = (chance as f32 * 1.5 *multiplier) as u16; }
        else if hp_percent <= 60 { chance = (chance as f32 * multiplier) as u16; }
        if self.pokeballs <= 0 { // check if don't have pokeball
            self.pokeballs = 0;
            println!("You don't have any Pokeball"); sleep();
            return false;
        }
        if player_team.len() == 6 { // check team full
            println!("Your team is full!"); sleep();
            return false;
        }
        clear_screen();
        println!("Throwing Pokéball... "); sleep();
        let roll = rand::rng().random_range(0..100); 
        if roll <= chance {
            println!("{}", "✨ SUCCESS! ✨".green().bold()); sleep();
            println!("You caught {}", wild_pokemon[index].name); sleep();
            self.pokeballs -= 1;
            // clone pokemon data into player's team
            player_team.push(Pokemon::new(wild_pokemon[index].name.clone(), wild_pokemon[index].max_hp, wild_pokemon[index].atk_dmg, 
            match wild_pokemon[index].pokemon_type { // match types of wild pokemon
                (PType::Normal, 0) => (PType::Normal, 0), (PType::Fire, 1) => (PType::Fire, 1),
                (PType::Water, 2) => (PType::Water, 2), (PType::Grass, 3) => (PType::Grass, 3),
                (PType::Electric, 4) => (PType::Electric, 4), (PType::Ice, 5) => (PType::Ice, 5),
                (PType::Fighting, 6) => (PType::Fighting, 6), (PType::Poison, 7) => (PType::Poison, 7),
                (PType::Ground, 8) => (PType::Ground, 8), (PType::Flying, 9) => (PType::Flying, 9),
                (PType::Psychic, 10) => (PType::Psychic, 10), (PType::Bug, 11) => (PType::Bug, 11),
                (PType::Rock, 12) => (PType::Rock, 12), (PType::Ghost, 13) => (PType::Ghost, 13),
                (PType::Dragon, 14) => (PType::Dragon, 14), (PType::Steel, 15) => (PType::Steel, 15),
                _ => (PType::Fairy, 16),
                }
                )
            );
            return true; // return true if caught
        } else {
            println!("{}", "💥 It broke free!".red().bold()); sleep();
            self.pokeballs -= 1;
            return false; // return false if failed
        }
    }
}
struct Game { // main game struct that holds player's pokemon team and enemy's pokemon team, coins and player's bag
    p_team: Vec<Pokemon>,
    e_team: Vec<Pokemon>,
    coins: u16,
    p_alive: u16,
    bag: Bag,
}

impl Game {

    fn new() -> Self {
        Game { p_team: Vec::new(), e_team: Vec::new(), coins: 0, p_alive: 0, bag: Bag::new(), }
    }

    fn select_difficulty(&mut self, prompt: &str, wild_encounter: bool) -> u16 { // select difficulty of wild encounter and trainer battle
        loop {
            let difficulty = get_int(prompt);
            let mut max = 2*difficulty; // enemy team size based on difficulty
            if wild_encounter { max = 1}
            self.e_team.clear(); // clear enemy's team
            match difficulty { // random pokemon types and stats and push into enemy's team
                1 => {
                    for _ in 0..max {
                        let randomed_type = Pokemon::random_type();
                        self.e_team.push(Pokemon::new(Pokemon::random_name(&randomed_type.0, difficulty), rand::rng().random_range(50..120), rand::rng().random_range(25..40), randomed_type));
                    }
                    return 1;
                    },
                2 => {
                    let randomed_type = Pokemon::random_type(); // Gym leader's pokemons are all the same type
                    for _ in 0..max {
                        self.e_team.push(Pokemon::new(Pokemon::random_name(&randomed_type.0, difficulty), rand::rng().random_range(120..200), rand::rng().random_range(40..60), randomed_type.clone()));
                    }
                    return 2;
                }
                3 => {
                    for _ in 0..max {
                        let randomed_type = Pokemon::random_type();
                        self.e_team.push(Pokemon::new(Pokemon::random_name(&randomed_type.0, difficulty), rand::rng().random_range(200..300), rand::rng().random_range(45..80), randomed_type));
                    }
                    return 3;
                }
                _ => {
                    println!("Invalid Choice");
                    continue;
                }
            }
        }
    }

    fn p_alive_count(&mut self) { // count player's alive pokemon
        self.p_alive = 0;
        for pkm in &self.p_team {
            if pkm.alive {
                self.p_alive += 1
            }
        }
    }

    fn my_pokemon (&self) { // use to show the list of pokemons in the team
        for (i, pokemon) in self.p_team.iter().enumerate() {
            println!("{}) {} HP: {} {}/{} {:?} ATK: {}", i + 1, pokemon.name, create_hp_bar(pokemon.hp, pokemon.max_hp, 15) ,pokemon.hp, pokemon.max_hp, pokemon.pokemon_type.0,pokemon.atk_dmg)
        }
    }

    fn add_pokemon (&mut self, pokemon: Pokemon) { // add pokemon to team
        self.p_team.push(pokemon);
    }

    fn release_pkm(&mut self, mut index: usize) { // player can choose to release
        index = index - 1; // error handling out of bound
        println!("Release {}? ", self.p_team[index].name);
        let confirm = get_int("Confirm(1 = yes, 2 = no)? ");
            match confirm {
                1 => {
                    println!("You released {}", self.p_team[index].name); sleep();
                    self.p_team.remove(index);
                },
                2 => println!("Canceled"),
                _ => println!("Invalid input")
            }
    }

    fn get_next_enemy_index(&self) -> Option<usize> { // get the next enemy pokemon index
        for i in 0..self.e_team.len() {
            if self.e_team[i].alive {
                return Some(i);
            }
        }
        None
    }

    fn battle (&mut self, difficulty: u16, wild_encounter: bool) { // main battle system, player attack first

        let mut p_active_index = 0; // first active pokemon in team
        let mut e_active_index = match self.get_next_enemy_index() {
            Some(index) => index,
            None => { println!("No enemy Pokemon available!"); return; }
        };
        if wild_encounter { println!("🌿 A wild {} appeared 🌿", self.e_team[e_active_index].name); sleep();} // for wild pokemon
        println!("<===== Battle =====>");
        loop {
            loop {
                // main battle interface
                clear_screen();
                println!("<===== Pokemons =====>");
                println!();
                println!("Opponent: {} {} {:?} ", self.e_team[e_active_index].name, create_hp_bar(self.e_team[e_active_index].hp, self.e_team[e_active_index].max_hp, 15), self.e_team[e_active_index].pokemon_type.0);
                println!("You: {} {} {}/{} {:?} ", self.p_team[p_active_index].name, create_hp_bar(self.p_team[p_active_index].hp, self.p_team[p_active_index].max_hp, 15), self.p_team[p_active_index].hp, self.p_team[p_active_index].max_hp, self.p_team[p_active_index].pokemon_type.0);
                println!();
                println!("<===== Action =====>");
                println!("\n⚔️ 1.Attack  🎒 2.Bag  👥 3.Pokemon  🏃 4.Run");
                let choice = get_int("Choice: ");
                match choice {
                1 => {
                    clear_screen();
                    if wild_encounter == false { // opponent randomly use potion
                        let chance = 20;
                        let roll = rand::rng().random_range(0..100);
                        if roll <= chance {
                        println!("The Opposing Trainer Used a {} on {}", "Potion".blue().bold(), self.e_team[e_active_index].name); sleep();
                        self.bag.potion(&mut self.e_team[e_active_index], true); // send in enemy team and true so enemy using potion won't reduce player's potion amount
                    }
                    }// player attack first
                    // result damage is player's pokemon atack times type effectiveness
                    // access type effectiveness from player's pokemon's type index, and enemy's pokemon's type index
                    let result_dmg = ((self.p_team[p_active_index].atk_dmg as f32) * TYPE_EFFECTIVENESS[self.p_team[p_active_index].pokemon_type.1][self.e_team[e_active_index].pokemon_type.1]) as u16;
                    self.e_team[e_active_index].hp -= result_dmg as i32;
                    println!("{} Attacks", self.p_team[p_active_index].name); sleep();
                    println!("{} took {} Damage from {}", self.e_team[e_active_index].name, result_dmg, self.p_team[p_active_index].name);
                    // if resulting attack is more than pokemon's attack then its super effective, and play bell sound
                    if self.p_team[p_active_index].atk_dmg < result_dmg { println!("{}", "It's Super Effective".white().bold()); print!("\x07"); std::io::stdout().flush().unwrap();}
                    // if resulting attack is more than pokemon's attack then its Not very effective
                    else if self.p_team[p_active_index].atk_dmg > result_dmg{ println!("It's Not very Effective");} sleep();

                    // check enemy dead
                    if self.e_team[e_active_index].hp <= 0 {
                        self.e_team[e_active_index].hp = 0;
                        self.e_team[e_active_index].alive = false;
                        println!("The opposing {} Fainted", self.e_team[e_active_index].name); sleep();
                        match self.get_next_enemy_index() { // get next enemy pokemon
                            Some(next_index) => {
                                e_active_index = next_index;
                                println!("Enemy sends out {}!", self.e_team[e_active_index].name); sleep();
                            },
                            None => { // no more enemy alive
                                println!("{}", "You won!".green().bold()); sleep();
                                let mut reward= 100 * difficulty;
                                if wild_encounter { reward = 10 * difficulty}
                                self.coins += reward;
                                println!("You Received {} Coins💰", reward); sleep();
                                return;
                            }
                        }
                    break;
                    }
                    // enemy attack, same logic as player's attack just change to enemy attacking
                    let result_dmg = ((self.e_team[e_active_index].atk_dmg as f32) * TYPE_EFFECTIVENESS[self.e_team[e_active_index].pokemon_type.1][self.p_team[p_active_index].pokemon_type.1]) as u16;
                    self.p_team[p_active_index].hp -= result_dmg as i32;
                    println!("The Opposing {} Attacks", self.e_team[e_active_index].name); sleep();
                    println!("{} took {} Damage from {}", self.p_team[p_active_index].name, result_dmg, self.e_team[e_active_index].name);
                    if self.e_team[e_active_index].atk_dmg < result_dmg { println!("{}", "It's SUPER EFFECTIVE!".white().bold()); print!("\x07"); std::io::stdout().flush().unwrap();}
                    else if self.e_team[e_active_index].atk_dmg > result_dmg { println!("It's not very Effective"); } sleep();

                    // check player pokemon dead, force choose new pokemon
                    if self.p_team[p_active_index].hp <= 0 {
                        self.p_team[p_active_index].hp = 0;
                        self.p_team[p_active_index].alive = false;
                        println!("{} Fainted", self.p_team[p_active_index].name);
                        self.p_alive_count();
                        while !self.p_team[p_active_index].alive {
                            self.my_pokemon(); // check if all fainted
                            if self.p_alive == 0 {
                                println!("You lost! All your Pokemon fainted!"); sleep();
                                if wild_encounter == false
                                {
                                    let mut lost = 50*difficulty;
                                    if self.coins < lost { lost = self.coins}
                                    println!("You Lost {} Coins💰", lost); sleep();
                                    self.coins -= lost;
                                }
                                return;
                            }
                            let mut choice = get_int("Change Active pokemon: ");
                            if choice <= 0 { choice = 0}
                            else { choice = choice - 1}
                            if choice >= (self.p_team.len()) as u16 { // check for out of bound choices
                                println!("Invalid choice");
                                continue;
                            }
                            if self.p_team[choice as usize].alive == false { // check for fainted pokemno
                                println!("{} has already Fainted", self.p_team[choice as usize].name); sleep();
                                continue;
                            }
                            println!("{} Comeback!", self.p_team[p_active_index].name); sleep();
                            p_active_index = choice as usize;
                            println!("{} I choose you", self.p_team[p_active_index].name); sleep();
                            break;
                        }
                    break;
                    }
                break;
                },
                2 => {
                    self.bag.print_bag();
                    println!("3) Go back");
                    let choice = get_int("choice ");
                    match choice {
                        1 => if wild_encounter {
                                let caught = self.bag.pokeball(&mut self.e_team, e_active_index,  &mut self.p_team, difficulty);
                                if caught { return; }
                            } else { println!("You can't catch a trainer's Pokemon!"); sleep(); },
                        2 => { self.bag.potion(&mut self.p_team[p_active_index], false); },
                        3 => continue,
                        _ => println!("Invalid input")
                    }
                },
                3 => { // change currrent active pokemon
                    loop {
                        self.my_pokemon();
                        let mut choice = get_int("Change Active pokemon: ");
                        if choice <= 0 { choice = 0}
                        else { choice = choice - 1}
                        if choice >= (self.p_team.len()) as u16 { println!("Invalid choice"); continue; }
                        if !self.p_team[choice as usize].alive { println!("{} has already Fainted", self.p_team[choice as usize].name); sleep(); break;}
                        println!("{} Comeback!", self.p_team[p_active_index].name); sleep();
                        p_active_index = choice as usize;
                        println!("{} I choose you", self.p_team[p_active_index].name); sleep();
                        break;
                    }
                },
                4 => { // if wild encounter then can run from battle
                    if wild_encounter { println!("You got away safely!"); sleep(); return; }
                    println!("You cannot run from trainer battle!"); sleep(); continue;
                }
                _ => println!("Invalid Choice")
                }
            }
        }
    }

    fn pokemart (&mut self) { // shop that sell pokeballs and potions
        loop{
            clear_screen();
            println!("1.{} 100 coins", "Pokeball".red().bold());
            println!("2.{} 50 coins", "Potion".blue().bold());
            println!("3.Go back");
            println!("{}: {}", "Coins".yellow().bold(),self.coins);
            let choice = get_int("Choice: ");
            match choice {
                1 => {
                    let amount = get_int("Amount: ");
                    let total = amount * 100;
                    println!("That will cost {}", total.to_string().white().bold());
                    if total as u16 > self.coins {
                        println!("You don't have enough coins"); sleep();
                        continue;
                    }
                    let confirm = get_int("Confirm(1 = yes, 2 = no)? ");
                    match confirm {
                        1 => {
                            println!("You bought {}x {}", amount, "Pokeballs".red().bold()); sleep();
                            self.bag.pokeballs += amount;
                            self.coins -= total;
                        },
                        2 => continue,
                        _ => { println!("Invalid input"); sleep(); }
                    }
                },

                2 => {
                    let amount = get_int("How many? ");
                    let total = amount * 50;
                    println!("That will cost {}", total.to_string().white().bold());
                    if total as u16 > self.coins {
                        println!("You don't have enough coins"); sleep(); continue;
                    }
                    let confirm = get_int("Confirm(1 = yes, 2 = no)? ");
                    match confirm {
                        1 => {
                            println!("You bought {}x {}", amount, "Potions".blue().bold()); sleep();
                            self.bag.potions += amount;
                            self.coins -= total;
                        },
                        2 => continue,
                        _ => {println!("Invalid input"); sleep(); }
                    }
                },
                3 => break,
                _ => { println!("Invalid choice"); sleep(); }
            }
        }
    }

    fn pokecenter(&mut self) { // heal all pokemons in the team
        for pkm in self.p_team.iter_mut() {
            pkm.hp = pkm.max_hp;
            pkm.alive = true;
        }
        println!("💚All your Pokemon have been {} to full health!💚", "healed".green().bold()); sleep();
    }

    fn starter (&mut self) { // at the start of the game select starter
        println!("Choose your first Pokemon"); sleep();
        println!("1. {} ==> {} Type", "Venusaur".green().bold(), "Grass".green().bold());
        println!("2. {} ==> {} Type", "Charizard".red().bold(), "Fire".red().bold());
        println!("3. {} ==> {} Type", "Blastoise".blue().bold(), "Water".blue().bold());
        loop {
            let starter = get_int("Choice: ");
            match starter {
                1 => {
                    println!("You chose {}", "Venusaur".green().bold());
                    self.add_pokemon(Pokemon::new("Venusaur".green().bold().to_string(), rand::rng().random_range(180..220), rand::rng().random_range(50..70), (PType::Grass, 3)));
                    break;
                },
                2 => {
                    println!("You chose {}", "Charizard".red().bold());
                    self.add_pokemon(Pokemon::new("Charizard".red().bold().to_string(), rand::rng().random_range(180..220), rand::rng().random_range(50..70), (PType::Fire, 1)));
                    break;
                },
                3 => {
                    println!("You chose {}", "Blastoise".blue().bold());
                    self.add_pokemon(Pokemon::new("Blastoise".blue().bold().to_string(), rand::rng().random_range(180..220), rand::rng().random_range(50..70), (PType::Water, 2)));
                    break;
                },
                _ => println!("Invalid Choice")
            }
        }
        sleep();
    }
}

fn main() {
    let mut game = Game::new();
    clear_screen();
    println!("{}", r#"
    ██████╗  ██████╗ ██╗  ██╗███████╗███╗   ███╗ ██████╗ ███╗   ██╗
    ██╔══██╗██╔═══██╗██║ ██╔╝██╔════╝████╗ ████║██╔═══██╗████╗  ██║
    ██████╔╝██║   ██║█████╔╝ █████╗  ██╔████╔██║██║   ██║██╔██╗ ██║
    ██╔═══╝ ██║   ██║██╔═██╗ ██╔══╝  ██║╚██╔╝██║██║   ██║██║╚██╗██║
    ██║     ╚██████╔╝██║  ██╗███████╗██║ ╚═╝ ██║╚██████╔╝██║ ╚████║
    ╚═╝      ╚═════╝ ╚═╝  ╚═╝╚══════╝╚═╝     ╚═╝ ╚═════╝ ╚═╝  ╚═══╝
    "#.yellow().bold());
    game.starter();
    loop {
        if game.p_team.len() == 0 {
            println!("Game over, you don't have any pokemon");
            return;
        }
        clear_screen();
        println!("<===== You want to =====>");
        println!("1. {}⚔️", "Battle with Trainer".red().bold());
        println!("2. {}🌿", "Encounter Wild Pokemons".green().bold());
        println!("3. {}🏪", "PokeMart".blue().bold());
        println!("4. {}🏥", "PokeCenter".magenta().bold());
        println!("5. {}🔴", "Your Pokemons".white().bold());
        println!("6. Exit Game");
        let choice = get_int("Choice: ");
        match choice {
            1 => {
                clear_screen();
                println!("<===== Battle with Trainer =====>");
                println!("1) Random Trainer");
                println!("2) Gym Leader");
                println!("3) ✨{}✨", "Champion".yellow().bold());
                let difficulty = game.select_difficulty("Select Difficulty: ", false);
                game.battle(difficulty, false);
            },

            2 => {
                clear_screen();
                println!("1. {} Areas    2. {} Areas    3. {} Areas", "Low-level".green().bold(), "Mid-level".yellow().bold(), "High-level".red().bold());
                let difficulty = game.select_difficulty("Choice: ", true);
                println!("You walk into 🌿{}🌿!", "High Grass".green().bold()); sleep();
                game.battle(difficulty, true);
            },
            3 => {
                clear_screen();
                println!("<===== You arrived at the Pokemart =====>"); sleep();
                game.pokemart();
            }
            4 => {
                clear_screen();
                println!("<===== You arrived at the Pokecenter =====>"); sleep();
                game.pokecenter();
            }
            5 => {
                clear_screen();
                println!("<===== Your Pokemons =====>");
                game.my_pokemon();
                let choice = get_int("Release Pokemon(7 = Go back): ") as usize;
                if choice > 0 && choice <= game.p_team.len() {
                    game.release_pkm(choice);
                }
                else if choice == 7 { continue }
                else { println!("Invalid choice") }
            }
            6 => {
                clear_screen();
                println!("<===== Exit =====>");
                return;
            },
            _ => println!("Invalid choice")
        }
    }
}

fn get_input(prompt: &str) -> String {
    print!("{}", prompt);
    stdout().flush().expect("Failed to flush");

    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("Failed to read line");
    input.trim().to_string()
}

fn get_int(prompt: &str) -> u16 {
    loop {
        let input = get_input(prompt);
        match input.parse::<u16>() {
            Ok(num) => return num,
            Err(_) => println!("input a valid Integer"),
        }
    }
}

fn create_hp_bar(current: i32, max: i32, width: usize) -> String { // pokemon HP Bar
    let pct = if max > 0 { current as f32 / max as f32 } else { 0.0 }; // pokemon hp percentage
    let filled = ((pct * width as f32) as usize).min(width);
    let filled_bar = "█".repeat(filled);
    let empty_bar = "░".repeat(width - filled);
    let colored_filled = if pct > 0.6 { filled_bar.green() } else if pct > 0.15 { filled_bar.yellow() } else { filled_bar.red()};
    format!("[{}{}]", colored_filled, empty_bar.dark_grey())
}

fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
    std::io::stdout().flush().unwrap();
}

fn sleep() {
    thread::sleep(Duration::from_millis(1300));
}