//! The placers of offices: desks, paper, screens, stationery, notices (the `office` theme of `world::tables::PLACER_THEME`).
//!
//! A module each, named as the placer is registered (`place_<name>` in
//! `<name>.rs`), with the helpers only it uses; `shared` holds what
//! several of them use; what placers of other themes use too is in `placers_kit`.
use game::base::state::PlacerFn;

mod abandoned_laptops;
mod alarm_clocks;
mod analog_clocks;
mod anatomy_charts;
mod bookshelves;
mod briefcases;
mod broken_pens;
mod broken_wall_clocks;
mod bulletin_boards;
mod business_cards;
mod c_ds;
mod cabinet_doors;
mod cassette_tapes;
mod ceramic_mugs;
mod chess_boards;
mod clipboards;
mod clock_radios;
mod digital_wall_clocks;
mod diplomas;
mod dropped_cell_phones;
mod dropped_clipboards;
mod dropped_mail_scatters;
mod easel_chalkboards;
mod eight_track_tapes;
mod envelopes;
mod first_aid_kits;
mod floor_books;
mod floor_newspapers;
mod floppy_disks;
mod framed_maps;
mod framed_photos;
mod handbaskets;
mod inspirational_posters;
mod lanyards;
mod letters;
mod metal_lockers;
mod newspaper_stacks;
mod newspapers;
mod no_smoking_signs;
mod off_hook_phones;
mod pagers;
mod paperback_books;
mod paperclip_clusters;
mod playing_cards;
mod post_it_stacks;
mod propaganda_posters;
mod reading_glasses_and_books;
mod rotary_phones;
mod school_desks;
mod shared;
mod small_card_stacks;
mod small_chess_pieces;
mod small_darts;
mod small_dice_pairs;
mod small_keys;
mod small_poker_chips;
mod small_radios;
mod small_remote_controls;
mod small_rotary_phones;
mod tape_rolls;
mod thermometers;
mod tissue_boxes;
mod travel_posters;
mod typewriters;
mod vintage_ads;
mod vintage_cameras;
mod vintage_typewriters;
mod walkie_talkies;
mod wall_calendars;
mod wall_chalkboards;
mod wall_clock;
mod wall_flashlights;
mod wall_pay_phones;
mod wall_phones;
mod wall_watches;
mod water_fountains;
mod wide_bookshelves;

/// Every office placer, by its registered name.
/// Where the theme's placers run among all the themes' (`world::placer_tables`,
/// written by `cargo xtask placers write` from these): the key is the pass's
/// place, every theme's keys spaced by ten, so a new placer takes a free key
/// between its neighbours and moves no other. A key is one theme's alone.
pub const RUN: &[(u32, &str)] = &[
    (100, "place_wall_clock"),
    (200, "place_bulletin_boards"),
    (210, "place_water_fountains"),
    (290, "place_clipboards"),
    (300, "place_cabinet_doors"),
    (320, "place_first_aid_kits"),
    (360, "place_wall_phones"),
    (380, "place_briefcases"),
    (420, "place_abandoned_laptops"),
    (440, "place_small_keys"),
    (450, "place_walkie_talkies"),
    (530, "place_wall_calendars"),
    (540, "place_no_smoking_signs"),
    (550, "place_digital_wall_clocks"),
    (560, "place_wall_watches"),
    (570, "place_clock_radios"),
    (590, "place_typewriters"),
    (600, "place_alarm_clocks"),
    (610, "place_vintage_cameras"),
    (620, "place_wall_flashlights"),
    (640, "place_tissue_boxes"),
    (650, "place_handbaskets"),
    (1050, "place_small_dice_pairs"),
    (1060, "place_small_card_stacks"),
    (1070, "place_small_chess_pieces"),
    (1080, "place_small_poker_chips"),
    (1090, "place_small_darts"),
    (1140, "place_small_remote_controls"),
    (1320, "place_broken_wall_clocks"),
    (1350, "place_wall_chalkboards"),
    (1480, "place_wall_calendars"),
    (1580, "place_cassette_tapes"),
    (1830, "place_newspaper_stacks"),
    (1840, "place_metal_lockers"),
    (1850, "place_dropped_mail_scatters"),
    (1880, "place_bulletin_boards"),
    (1910, "place_bookshelves"),
    (1920, "place_small_radios"),
    (1940, "place_wall_pay_phones"),
    (2060, "place_dropped_cell_phones"),
    (2100, "place_paperclip_clusters"),
    (2130, "place_broken_pens"),
    (2160, "place_lanyards"),
    (2220, "place_post_it_stacks"),
    (2240, "place_tape_rolls"),
    (2260, "place_paperback_books"),
    (2300, "place_dropped_clipboards"),
    (2360, "place_inspirational_posters"),
    (2690, "place_analog_clocks"),
    (2710, "place_envelopes"),
    (2720, "place_framed_photos"),
    (2740, "place_business_cards"),
    (2760, "place_diplomas"),
    (2780, "place_playing_cards"),
    (2790, "place_floppy_disks"),
    (2800, "place_c_ds"),
    (2810, "place_pagers"),
    (2920, "place_thermometers"),
    (2940, "place_8_track_tapes"),
    (3480, "place_reading_glasses_and_books"),
    (3490, "place_newspapers"),
    (3500, "place_letters"),
    (3530, "place_off_hook_phones"),
    (3540, "place_chess_boards"),
    (3640, "place_bulletin_boards"),
    (3810, "place_wide_bookshelves"),
    (3880, "place_travel_posters"),
    (3900, "place_propaganda_posters"),
    (3920, "place_vintage_typewriters"),
    (3930, "place_anatomy_charts"),
    (3940, "place_easel_chalkboards"),
    (3950, "place_school_desks"),
    (3970, "place_framed_maps"),
    (4030, "place_vintage_ads"),
    (4330, "place_small_rotary_phones"),
    (4370, "place_ceramic_mugs"),
    (4390, "place_floor_newspapers"),
    (4470, "place_rotary_phones"),
    (4550, "place_floor_books"),
];

pub fn register(r: &mut Vec<(&'static str, PlacerFn)>) {
    r.push(("place_8_track_tapes", eight_track_tapes::place_8_track_tapes));
    r.push(("place_abandoned_laptops", abandoned_laptops::place_abandoned_laptops));
    r.push(("place_alarm_clocks", alarm_clocks::place_alarm_clocks));
    r.push(("place_analog_clocks", analog_clocks::place_analog_clocks));
    r.push(("place_anatomy_charts", anatomy_charts::place_anatomy_charts));
    r.push(("place_bookshelves", bookshelves::place_bookshelves));
    r.push(("place_briefcases", briefcases::place_briefcases));
    r.push(("place_broken_pens", broken_pens::place_broken_pens));
    r.push(("place_broken_wall_clocks", broken_wall_clocks::place_broken_wall_clocks));
    r.push(("place_bulletin_boards", bulletin_boards::place_bulletin_boards));
    r.push(("place_business_cards", business_cards::place_business_cards));
    r.push(("place_c_ds", c_ds::place_cds));
    r.push(("place_cabinet_doors", cabinet_doors::place_cabinet_doors));
    r.push(("place_cassette_tapes", cassette_tapes::place_cassette_tapes));
    r.push(("place_ceramic_mugs", ceramic_mugs::place_ceramic_mugs));
    r.push(("place_chess_boards", chess_boards::place_chess_boards));
    r.push(("place_clipboards", clipboards::place_clipboards));
    r.push(("place_clock_radios", clock_radios::place_clock_radios));
    r.push(("place_digital_wall_clocks", digital_wall_clocks::place_digital_wall_clocks));
    r.push(("place_diplomas", diplomas::place_diplomas));
    r.push(("place_dropped_cell_phones", dropped_cell_phones::place_dropped_cell_phones));
    r.push(("place_dropped_clipboards", dropped_clipboards::place_dropped_clipboards));
    r.push(("place_dropped_mail_scatters", dropped_mail_scatters::place_dropped_mail_scatters));
    r.push(("place_easel_chalkboards", easel_chalkboards::place_easel_chalkboards));
    r.push(("place_envelopes", envelopes::place_envelopes));
    r.push(("place_first_aid_kits", first_aid_kits::place_first_aid_kits));
    r.push(("place_floor_books", floor_books::place_floor_books));
    r.push(("place_floor_newspapers", floor_newspapers::place_floor_newspapers));
    r.push(("place_floppy_disks", floppy_disks::place_floppy_disks));
    r.push(("place_framed_maps", framed_maps::place_framed_maps));
    r.push(("place_framed_photos", framed_photos::place_framed_photos));
    r.push(("place_handbaskets", handbaskets::place_handbaskets));
    r.push(("place_inspirational_posters", inspirational_posters::place_inspirational_posters));
    r.push(("place_lanyards", lanyards::place_lanyards));
    r.push(("place_letters", letters::place_letters));
    r.push(("place_metal_lockers", metal_lockers::place_metal_lockers));
    r.push(("place_newspaper_stacks", newspaper_stacks::place_newspaper_stacks));
    r.push(("place_newspapers", newspapers::place_newspapers));
    r.push(("place_no_smoking_signs", no_smoking_signs::place_no_smoking_signs));
    r.push(("place_off_hook_phones", off_hook_phones::place_off_hook_phones));
    r.push(("place_pagers", pagers::place_pagers));
    r.push(("place_paperback_books", paperback_books::place_paperback_books));
    r.push(("place_paperclip_clusters", paperclip_clusters::place_paperclip_clusters));
    r.push(("place_playing_cards", playing_cards::place_playing_cards));
    r.push(("place_post_it_stacks", post_it_stacks::place_post_it_stacks));
    r.push(("place_propaganda_posters", propaganda_posters::place_propaganda_posters));
    r.push(("place_reading_glasses_and_books", reading_glasses_and_books::place_reading_glasses_and_books));
    r.push(("place_rotary_phones", rotary_phones::place_rotary_phones));
    r.push(("place_school_desks", school_desks::place_school_desks));
    r.push(("place_small_card_stacks", small_card_stacks::place_small_card_stacks));
    r.push(("place_small_chess_pieces", small_chess_pieces::place_small_chess_pieces));
    r.push(("place_small_darts", small_darts::place_small_darts));
    r.push(("place_small_dice_pairs", small_dice_pairs::place_small_dice_pairs));
    r.push(("place_small_keys", small_keys::place_small_keys));
    r.push(("place_small_poker_chips", small_poker_chips::place_small_poker_chips));
    r.push(("place_small_radios", small_radios::place_small_radios));
    r.push(("place_small_remote_controls", small_remote_controls::place_small_remote_controls));
    r.push(("place_small_rotary_phones", small_rotary_phones::place_small_rotary_phones));
    r.push(("place_tape_rolls", tape_rolls::place_tape_rolls));
    r.push(("place_thermometers", thermometers::place_thermometers));
    r.push(("place_tissue_boxes", tissue_boxes::place_tissue_boxes));
    r.push(("place_travel_posters", travel_posters::place_travel_posters));
    r.push(("place_typewriters", typewriters::place_typewriters));
    r.push(("place_vintage_ads", vintage_ads::place_vintage_ads));
    r.push(("place_vintage_cameras", vintage_cameras::place_vintage_cameras));
    r.push(("place_vintage_typewriters", vintage_typewriters::place_vintage_typewriters));
    r.push(("place_walkie_talkies", walkie_talkies::place_walkie_talkies));
    r.push(("place_wall_calendars", wall_calendars::place_wall_calendars));
    r.push(("place_wall_chalkboards", wall_chalkboards::place_wall_chalkboards));
    r.push(("place_wall_clock", wall_clock::place_wall_clock));
    r.push(("place_wall_flashlights", wall_flashlights::place_wall_flashlights));
    r.push(("place_wall_pay_phones", wall_pay_phones::place_wall_pay_phones));
    r.push(("place_wall_phones", wall_phones::place_wall_phones));
    r.push(("place_wall_watches", wall_watches::place_wall_watches));
    r.push(("place_water_fountains", water_fountains::place_water_fountains));
    r.push(("place_wide_bookshelves", wide_bookshelves::place_wide_bookshelves));
}

#[cfg(test)]
mod tests {
    #[test]
    fn smoke() {
        let mut list = vec![];
        super::register(&mut list);
        assert_eq!(list.len(), 76);
        game::debug::testkit::smoke_placers(&list);
    }
}
