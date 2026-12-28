//! Each Pokémon form's name as the game's own Pokédex writes it, in every game pa3ds reads.
//!
//! A file of the system text holds them (ORAS's and X's 5, Sun's 114 and Ultra Sun's 119): a line a
//! species by its national number for its first form, empty for most ("Baile Style" for Oricorio,
//! "Plant Cloak" for Burmy), a line between, then every species' other forms one after another in
//! national order, to the file's end. How many forms a species has is its stats' +0x20. Read in
//! Omega Ruby (spike 222: 723 "Mega Venusaur" to 912 "Hoopa Unbound"), and in Alpha Sapphire, X, Y,
//! Sun, Moon, Ultra Sun and Ultra Moon, every species' forms laid out to the file's last line in each
//! (2026-12-22). Raichu's second is "Alola Form", Oricorio's "Pom-Pom Style", "Pa'u Style" and
//! "Sensu Style", Necrozma's "Dusk Mane", "Dawn Wings" and "Ultra Necrozma".

use std::collections::HashSet;

use indexmap::IndexMap;

use crate::core::words::own;
use crate::games::common::pokemon::Pokemon;
use crate::py;

/// (species, form) -> what the game calls the form, for each species whose forms it tells
/// apart by name, its first form's included where the game names that: Unown's 28 are each "One
/// form", and go unnamed, and a form called only by its species' name is no form's name, as
/// Kyogre, Groudon, Rotom and Kyurem's first forms are. `counts` is how many forms each species
/// has, and `species` what each is called, by its national number. None at all where the lines
/// do not come out even: a file laid out otherwise is not read.
pub fn form_names(
    names: &[String],
    counts: &[i64],
    species: &[String],
) -> IndexMap<(i64, i64), String> {
    let mut line = counts.len() as i64;
    let mut out: IndexMap<(i64, i64), String> = IndexMap::new();
    if names.len() as i64 <= line {
        return out;
    }
    for (number, &count) in counts.iter().enumerate() {
        let mut mine: Vec<&String> = vec![&names[number]];
        mine.extend(py::slice(names, line + 1, line + count));
        line += (count - 1).max(0);
        let called = species.get(number).map_or("", String::as_str);
        if mine.iter().collect::<HashSet<_>>().len() > 1 {
            for (form, name) in mine.into_iter().enumerate() {
                if !name.is_empty() && name != called {
                    out.insert((number as i64, form as i64), name.clone());
                }
            }
        }
    }
    if line == names.len() as i64 - 1 {
        out
    } else {
        IndexMap::new()
    }
}

/// A Pokémon called by its form as well: the form's name alone where it holds the name, "Mega
/// Venusaur♂", else the form's and then the name, "Alola Form Raichu♂", "Mega Blaziken Blaze♂".
pub fn with_form(name: &str, sign: &str, form: &str) -> String {
    if form.contains(name) {
        format!("{form}{sign}")
    } else {
        own(
            "pokemon-form",
            &[("name", &format!("{name}{sign}")), ("form", &form)],
        )
    }
}

/// A Pokémon in battle called by what the battle draws of it and never names, its form and that
/// it is shiny, "Shiny Alola Form Raichu♂", or None where its name and sign say it all.
pub fn looks(
    mon: &Pokemon,
    name: &str,
    sign: &str,
    forms: &IndexMap<(i64, i64), String>,
) -> Option<String> {
    let form = forms.get(&(mon.species, mon.form));
    let called = match form {
        None => format!("{name}{sign}"),
        Some(form) => with_form(name, sign, form),
    };
    if mon.shiny {
        return Some(own("shiny-pokemon", &[("name", &called)]));
    }
    form.map(|_form| called)
}
