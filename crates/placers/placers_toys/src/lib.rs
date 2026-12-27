//! The placers of toys and games: dolls, blocks, cards, dice, children's things (the `toys` theme of `world::tables::PLACER_THEME`).
//!
//! A module each, named as the placer is registered (`place_<name>` in
//! `<name>.rs`), with the helpers only it uses; `shared` holds what
//! several of them use; what placers of other themes use too is in `placers_kit`.
use game::base::state::PlacerFn;

mod action_figures;
mod baby_bottles;
mod baby_crib_fragments;
mod baby_rattles;
mod broken_whole_dolls;
mod building_blocks;
mod child_drawings;
mod children_shoes;
mod childrens_books;
mod childrens_tea_sets;
mod coloring_books;
mod crayon_graffiti;
mod deflated_balls;
mod doll_body_parts;
mod doll_heads;
mod drawing_papers;
mod hobby_horses;
mod hopscotch_chalks;
mod lego_bricks;
mod magnetic_letters;
mod music_sheets;
mod overturned_tricycles;
mod plush_bears;
mod puzzle_pieces;
mod rubber_balls;
mod shared;
mod sippy_cups;
mod small_dolls;
mod small_maracas;
mod small_metronomes;
mod small_pinwheels;
mod small_skateboards;
mod small_toy_microphones;
mod small_toy_pianos;
mod small_toy_planes;
mod small_toy_swords;
mod small_xylophones;
mod small_yo_yos;
mod stuffed_elephants;
mod stuffed_rabbits;
mod teddy_bears;
mod toy_cars;
mod toy_drums;
mod worn_teddy_bears;

/// Every toys placer, by its registered name.
/// Where the theme's placers run among all the themes' (`world::placer_tables`,
/// written by `cargo xtask placers write` from these): the key is the pass's
/// place, every theme's keys spaced by ten, so a new placer takes a free key
/// between its neighbours and moves no other. A key is one theme's alone.
pub const RUN: &[(u32, &str)] = &[
    (680, "place_plush_bears"),
    (690, "place_rubber_balls"),
    (700, "place_drawing_papers"),
    (710, "place_children_shoes"),
    (720, "place_building_blocks"),
    (730, "place_toy_cars"),
    (740, "place_small_dolls"),
    (750, "place_small_pinwheels"),
    (760, "place_small_yo_yos"),
    (770, "place_toy_drums"),
    (790, "place_childrens_books"),
    (950, "place_small_maracas"),
    (960, "place_small_xylophones"),
    (970, "place_music_sheets"),
    (980, "place_small_metronomes"),
    (1100, "place_hopscotch_chalks"),
    (1120, "place_small_toy_planes"),
    (1130, "place_small_skateboards"),
    (1150, "place_magnetic_letters"),
    (1170, "place_small_toy_microphones"),
    (1180, "place_small_toy_pianos"),
    (1190, "place_small_toy_swords"),
    (1330, "place_doll_heads"),
    (1380, "place_baby_crib_fragments"),
    (1390, "place_doll_body_parts"),
    (1400, "place_worn_teddy_bears"),
    (1470, "place_overturned_tricycles"),
    (1530, "place_coloring_books"),
    (1590, "place_crayon_graffiti"),
    (1710, "place_childrens_tea_sets"),
    (1960, "place_deflated_balls"),
    (2600, "place_rubber_balls"),
    (2820, "place_lego_bricks"),
    (2830, "place_teddy_bears"),
    (2840, "place_toy_cars"),
    (2850, "place_puzzle_pieces"),
    (2860, "place_action_figures"),
    (2870, "place_building_blocks"),
    (2880, "place_baby_rattles"),
    (2910, "place_sippy_cups"),
    (2930, "place_baby_bottles"),
    (2950, "place_stuffed_rabbits"),
    (2960, "place_stuffed_elephants"),
    (3390, "place_child_drawings"),
    (4210, "place_broken_whole_dolls"),
    (4220, "place_hobby_horses"),
];

pub fn register(r: &mut Vec<(&'static str, PlacerFn)>) {
    r.push(("place_action_figures", action_figures::place_action_figures));
    r.push(("place_baby_bottles", baby_bottles::place_baby_bottles));
    r.push(("place_baby_crib_fragments", baby_crib_fragments::place_baby_crib_fragments));
    r.push(("place_baby_rattles", baby_rattles::place_baby_rattles));
    r.push(("place_broken_whole_dolls", broken_whole_dolls::place_broken_whole_dolls));
    r.push(("place_building_blocks", building_blocks::place_building_blocks));
    r.push(("place_child_drawings", child_drawings::place_child_drawings));
    r.push(("place_children_shoes", children_shoes::place_children_shoes));
    r.push(("place_childrens_books", childrens_books::place_childrens_books));
    r.push(("place_childrens_tea_sets", childrens_tea_sets::place_childrens_tea_sets));
    r.push(("place_coloring_books", coloring_books::place_coloring_books));
    r.push(("place_crayon_graffiti", crayon_graffiti::place_crayon_graffiti));
    r.push(("place_deflated_balls", deflated_balls::place_deflated_balls));
    r.push(("place_doll_body_parts", doll_body_parts::place_doll_body_parts));
    r.push(("place_doll_heads", doll_heads::place_doll_heads));
    r.push(("place_drawing_papers", drawing_papers::place_drawing_papers));
    r.push(("place_hobby_horses", hobby_horses::place_hobby_horses));
    r.push(("place_hopscotch_chalks", hopscotch_chalks::place_hopscotch_chalks));
    r.push(("place_lego_bricks", lego_bricks::place_lego_bricks));
    r.push(("place_magnetic_letters", magnetic_letters::place_magnetic_letters));
    r.push(("place_music_sheets", music_sheets::place_music_sheets));
    r.push(("place_overturned_tricycles", overturned_tricycles::place_overturned_tricycles));
    r.push(("place_plush_bears", plush_bears::place_plush_bears));
    r.push(("place_puzzle_pieces", puzzle_pieces::place_puzzle_pieces));
    r.push(("place_rubber_balls", rubber_balls::place_rubber_balls));
    r.push(("place_sippy_cups", sippy_cups::place_sippy_cups));
    r.push(("place_small_dolls", small_dolls::place_small_dolls));
    r.push(("place_small_maracas", small_maracas::place_small_maracas));
    r.push(("place_small_metronomes", small_metronomes::place_small_metronomes));
    r.push(("place_small_pinwheels", small_pinwheels::place_small_pinwheels));
    r.push(("place_small_skateboards", small_skateboards::place_small_skateboards));
    r.push(("place_small_toy_microphones", small_toy_microphones::place_small_toy_microphones));
    r.push(("place_small_toy_pianos", small_toy_pianos::place_small_toy_pianos));
    r.push(("place_small_toy_planes", small_toy_planes::place_small_toy_planes));
    r.push(("place_small_toy_swords", small_toy_swords::place_small_toy_swords));
    r.push(("place_small_xylophones", small_xylophones::place_small_xylophones));
    r.push(("place_small_yo_yos", small_yo_yos::place_small_yo_yos));
    r.push(("place_stuffed_elephants", stuffed_elephants::place_stuffed_elephants));
    r.push(("place_stuffed_rabbits", stuffed_rabbits::place_stuffed_rabbits));
    r.push(("place_teddy_bears", teddy_bears::place_teddy_bears));
    r.push(("place_toy_cars", toy_cars::place_toy_cars));
    r.push(("place_toy_drums", toy_drums::place_toy_drums));
    r.push(("place_worn_teddy_bears", worn_teddy_bears::place_worn_teddy_bears));
}

#[cfg(test)]
mod tests {
    #[test]
    fn smoke() {
        let mut list = vec![];
        super::register(&mut list);
        assert_eq!(list.len(), 43);
        game::debug::testkit::smoke_placers(&list);
    }
}
