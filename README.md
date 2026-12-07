# Terminal Pokémon Battle Game

A turn-based Pokémon game that runs in the terminal, written in Rust.

I built this in my first year at KMITL as a midterm project, when we had only learned up to structs. All of the code is my own.

Starter Selection
![Starter selection screenshot](screenshots/pokemon_selection.png)

Menu
![Menu screenshot](screenshots/menu.png)

Battle
![Battle screenshot](screenshots/battle.png)

Catching Pokemon
![Catching Pokemon screenshot](screenshots/catch.png)

## Features

- **Starter selection** at the beginning of the game
- **Trainer battles:** random trainers, gym leaders and the champion, with prize money for winning and a penalty for losing
- **Wild encounters** in low-, mid- and high-level areas. Higher-level areas spawn stronger Pokémon and bigger enemy teams (for example, Mewtwo can show up in high-level areas but Abra never does)
- **Type effectiveness:** all 17 types, using a full effectiveness table
- **Catching:** the catch chance goes up as the wild Pokémon's HP goes down and drops in harder areas
- **Team management:** view your team and release Pokémon
- **PokéMart:** buy Poké Balls and Potions with the money you earn
- **PokéCenter:** heal your whole team
- **Colored terminal UI** with HP bars (using `crossterm`)

## What I practiced

- Structs, enums and `impl` blocks (`Pokemon`, `Bag`, `Game`, `PType`)
- Vectors for the player's and enemy's teams
- `match` for menus and game logic
- Random generation with the `rand` crate

## How to run

You need [Rust](https://www.rust-lang.org/tools/install) installed.

```bash
git clone https://github.com/TUNERXD/pokemon-text-turn-based-game.git
cd pokemon-text-turn-based-game
cargo run
```
