# References: the doors

Gathered on 2026-11-16 by research agents, one a door, for the doors' remake
by the asset pipeline ([`../plan/DOORS.md`](../plan/DOORS.md)): the
measurements, materials, palette, references (each with its licence class)
and where such doors are found. The dossiers that use them are
`assets/src/props/<door>/` (their `references.toml` number the references
as these notes do); what could not be verified is listed in each. Kept as
found. The blast door's (6) was gathered on 2026-11-18, for the facility's
blast door ([`../plan/FACILITY.md`](../plan/FACILITY.md) F10).

## 1. The exit door (`exit_door`)
Subject: the flush, solid-core, wood-veneer fire door (20-90 min) from an office corridor to the exit
stair, in its pressed-steel frame, with its hinges, lever, closer and kick plate, and the lit EXIT sign
over it. Offices in North America or Europe, 1980s-2000s. Companion data: `exit_door.toml`. Reference
numbers below match the order of its `[[ref]]` entries.

Status markers: **VERIFIED** = read on the page or in the PDF text. **SEARCH-ONLY** = seen only in a
search-result summary. **DERIVED** = computed, working shown. **ESTIMATE** = no source.

Commons SHA-1s come from the imageinfo API. Three were also checked against downloaded originals
(Wooden_fire_door.JPG, Fire_door_label.jpg, ISO_7010_E001.svg) and all three matched.

### References

Free (11); every image *viewed*; Commons page links are in the TOML.

1. Wooden fire door, Palo Alto office (CC BY-SA 3.0, BrokenSphere): light maple/birch leaf, amber
   clear finish, lever at ~0.45 of leaf height, closer on the top rail by the hinge edge, grey frame.
2. Texas hotel stairwell fire door (CC BY 3.0, Achim Hering): walnut-look veneer, almond HM frame,
   3 hinges, round-rose lever, pull-side closer, vision lite, stair ID sign. A hotel, same assembly.
3. Door closer (PD, Wesha): aluminium closer and regular arm on a stair door; cream head, its stop.
4. Empty hallway with exit sign, Herndon VA (CC BY-SA 4.0, Yitzilitt): office-type corridor, white
   thermoplastic red-letter sign on a ceiling canopy, khaki-painted steel door and frame.
5. Faculty Office Building hallway, BYU (CC BY-SA 2.0, Ben P L): green-letter sign hung over an
   office corridor; small in frame (letter strokes ~3 px in the 960 px thumbnail).
6. Basement Exit Sign (CC0, MarkBuckawicki): grimy yellow-grey thermoplastic sign, cobwebs, askew.
7. Emergency exit UK 001 (CC BY 4.0, HarJIT): lit Thorn box sign (running man + arrow) just above a
   door head, closers on the leaves below.
8. Abandoned Buzz Bingo hall fire exit, Chatham UK (CC BY-SA 4.0, OathOn): box sign over the head,
   stickers, debris. Not an office and a steel push-bar door: use for neglect and sign placement only.
9. Fire door label (CC BY-SA 3.0, Ben Schumin): Steelcraft 1-1/2 h (B) label, chipped dirty paint.
10. ISO 7010 E001 vector (PD, MaxxL): fill `#237F52`; E002 mirror is File:ISO_7010_E002.svg
    (sha1 dd4b9544…). File downloaded.
11. OSHA 29 CFR 1910.37 (US government, PD), read only (`sampled = false`).

Limited (9): looked at and measured only.

12. LCN 4040XP cut sheet (Allegion). PDF text extracted with pypdf; drawings not seen as images.
13. Steelcraft Technical Data Manual, Frames (Allegion). PDF text extracted; profile drawing not
    seen as an image.
14. Hager commercial hinge catalogue 2016. PDF text extracted.
15. Schlage ND series data sheet (Allegion). PDF text extracted.
16. Rockwood K1050 10" kick plate, Doorways Plus listing. Page text read.
17. idighardware.com, "Decoded: allowable clearances for fire door assemblies" (NFPA 80, 2022).
    Page text read.
18. LSI EX thermoplastic exit sign spec sheet. PDF text extracted.
19. Premdor FD30 oak flush veneer door 2040x926x44, Jewson listing. Page text read.
20. Whitecroft Lighting, "Emergency lighting: a practical guide" (UK, era of BS 5266-1:1988). PDF
    text extracted.

### The leaf

- Nominal 3'0" x 7'0" x 1-3/4" = **914 x 2134 x 44 mm**. VERIFIED [14]: Hager names this as the
  reference door for three hinges.
- UK metric FD30: **2040 x 926 x 44 mm**, oak veneer. VERIFIED [19]: "veneered edge to edge with
  concealed vertical edge lipping's" and "factory lacquered".
- FD60 is 54 mm thick in the UK. SEARCH-ONLY (Halspan Prima entry on NBS Source).
- Core: mineral core for rated doors, stave core for non-rated. Also VERIFIED:
  - "solid core flush doors with transparent factory finish, generally installed in metal frames";
  - fire labels fixed on the hinge edge.

  Source: Columbia University design requirements, Wood Doors 08 14 00 (2011),
  https://cufo.columbia.edu/sites/cufo.columbia.edu/files/content/ARCH_SECTION_081400_-_WOOD_DOORS.pdf.
  Read but not given a ref number; its clearances duplicate [17].
- Veneer colour: VT Industries' bulletin (VERIFIED, not a ref) says natural birch and maple mix white
  sapwood with red/brown heartwood, and that this "cannot be controlled". "Select White" (all
  sapwood) maple or birch gives the uniform pale look. Plain-sliced red oak is the other common
  1980s-90s face. ESTIMATE: no oak photo was sampled.
  https://www.vtindustries.com/webres/File/architectural-doors/Technical%20Bulletins/VT-Technical-Bulletin-Natural-Veneer-and-Variations.pdf
- Edges: in North America the vertical edges are same-species hardwood (the face veneer runs to a
  visible edge band). ESTIMATE from photos [1][2]. UK leaves have concealed lippings [19].
- Ageing of the finish: maple and white veneers yellow to amber under light, and cherry darkens.
  SEARCH-ONLY (Tabu and Wolf guidance in a search summary). Photo [1] shows the amber cast.

### The frame (pressed steel, "hollow metal")

All VERIFIED from [13] (Steelcraft F series) unless marked.

- Face **2" (50/51 mm)** on jambs and head; optional **4" (102 mm)** head in masonry.
- Stop **5/8" (16 mm)**. Door rabbet **1-15/16" (49 mm)** for a 1-3/4" leaf. Single-rabbet side 1-9/16" (40 mm).
- Return/backbend **1/2" (13 mm)**, or 7/16" (11 mm) on the 5-3/4" depth.
- Double rabbet is standard. Jamb depths run 4-1/2"-20" (114-508 mm).
- Typical stud-wall depth is 5-3/4" (146 mm). SEARCH-ONLY for the wall pairing: a 6-3/4" jamb fits a
  5-3/4" wall, per a Door Closers USA listing.
- Steel 16 ga 0.053" (1.3 mm), 14 ga 0.067" (1.7 mm), 12 ga 0.093" (2.3 mm). Factory primer to
  ANSI A250.10.
- Hinge reinforcement for a 4-1/2" (114 mm) hinge is standard, 5" optional; 7 ga.
- Strike prep 4-7/8" ASA. Strike centreline **40-5/16" (1024 mm)**, labelled in the elevation
  drawing. The drawing also carries "9-3/4" (248 mm)", "10-3/8" (264 mm)" and "Equal" near the
  hinges, but the text extraction does not show what they are measured from. Read them as the hinge
  layout only as an ESTIMATE: top hinge about 250 mm below the head, bottom hinge about 250-265 mm
  above the floor, middle hinge equally spaced.
- Top of the head above the floor: 2134 + 51 = **2185 mm**. DERIVED (frame opening = nominal leaf
  height is an ESTIMATE of common practice; the leaf is shortened by the gaps below).
- Net leaf height: 2134 − 3 (head gap) − 19 (undercut) ≈ **2112 mm**. DERIVED from [17]. Pre-fit
  doors are ordered this way. ESTIMATE that a given door was.
- Painted colours seen: dark grey [1], almond/beige [2], cream [3], khaki [4]. VERIFIED by viewing.
  Frames are usually painted to match the walls or the door hardware. ESTIMATE.
- Wood frame with casing: possible in some offices, but no source was found. Every photo found shows
  a steel frame.

### Clearances

- Head and jambs: **1/8" (3 mm) max** for flush wood doors rated over 1/3 h, and 1/8" ±1/16" for
  20-minute doors in HM frames. Bottom: **3/4" (19 mm) max** to the finished floor. All VERIFIED [17].
- Columbia's standard says the same: 1/8" at the edges and top, 3/4" above the finished floor.
  VERIFIED.
- UK: about 3 mm (2-4 mm) leaf-to-frame gaps; threshold 6-10 mm for fire-only doors, 3 mm with smoke
  control. SEARCH-ONLY.

### Hardware

- **Hinges** [14], all VERIFIED:
  - three per leaf for doors over 60" and up to 90";
  - 4-1/2" high for 1-3/4" doors up to 36" wide;
  - BB1279 is 4-1/2 x 4-1/2" (114 x 114 mm), 0.134" (3.4 mm) leaf, 5 knuckles, non-rising
    removable pin with button tip;
  - "Use ball bearing hinge when door closer is installed on door".

  Finish US26D (652, satin chrome plated) is SEARCH-ONLY (dealer listing). Photos [1][2] show
  satin-grey hinges.
- **Lever lockset** [15]: rose **3-7/16" (87 mm)** across; default latch 2-3/4" (70 mm) backset with
  a 1-1/8 x 2-1/4" faceplate; ANSI strike 1-1/4 x 4-7/8"; 1-3/4" door. Finish 626 satin chrome or
  630 satin stainless. All VERIFIED.
  - Rhodes lever length 4-7/8" (124 mm), projection about 2-1/2". SEARCH-ONLY (Ferguson/Build.com
    listings).
  - The sheet only states "lever lengths vary".
  - Lever centreline height ≈ strike centreline ≈ **1024 mm**. DERIVED: a cylindrical lock's latch
    sits on the lever axis. In photo [2] it sits at about 0.43 of the leaf height (DERIVED, with
    perspective).
  - A stair door may be a passage set or a keyed storeroom set. ESTIMATE.
- **Closer** [12] (LCN 4040XP; the 4041 was its 1980s-2000s predecessor, ESTIMATE):
  - Body 12-1/4" (311 mm) long. VERIFIED.
  - 3-1/2" (89 mm) high. VERIFIED as a drawing label beside the body; Build.com and FHC listings
    give the same height (SEARCH-ONLY).
  - 2-1/4" (57 mm) projection. VERIFIED as a label; the axis is inferred, and Build.com's
    "Projection 2.25 in" agrees.
  - Hinge (pull) side mount needs 3-3/4" (95 mm) of top rail, otherwise a -18 plate is added.
    Opens to 120°. Both VERIFIED.
  - Stock finish 689 aluminium powder coat. VERIFIED.
  - Leaks: the sheet sells "full complement bearings … to reduce potential leaks" and positive-stop
    valves that "eliminate leaking". VERIFIED. That closers weep oil down the leaf as they age is
    ESTIMATE, inferred from that wording.
  - Placement: on the corridor (pull) side of a stair door the body sits on the top rail near the
    hinge edge, the arm to a shoe on the head [1][2][3]. Seen in photos. On the push side, a
    parallel arm lies flat along the head [7].
- **Kick plate** [16]: Rockwood K1050, **10" (254 mm)** high, **0.050" (1.27 mm)** stainless,
  US32D/630 satin, four edges bevelled, #6 x 5/8" screws. "Typically sized 2 inches less than the
  door width" gives **34" (864 mm)** on a 36" leaf. VERIFIED, then DERIVED.
  - It sits on the push side, flush with the leaf's bottom edge. ESTIMATE. That NFPA 80 lets plates up to
    16" high go on rated doors without a label is from memory, also ESTIMATE.
  - None of the free photos show a kick plate.

### EXIT sign: North America

- Letters at least **6" (152 mm)** high, principal strokes at least **3/4" (19 mm)**. Face lit to at
  least **5 fc (54 lux)**. VERIFIED [11].
- LSI EX: 6" letters, 3/4" stroke. VERIFIED [18].
- NFPA 101 adds letters at least 2" wide (except I) with 3/8" spacing. ESTIMATE, from memory; the
  Wikipedia article does not give it.
- Red is traditional in the US; either red or green is allowed. Canada's 2010 code moved to the green
  running man. VERIFIED (Wikipedia "Exit sign", read, not a ref).
- Housing:
  - LSI EX: dimension labels 11.81 / 7.25 / 1.81 in, plus 8.25 / 4.63 in for the canopy. VERIFIED.
    Read as **300 W x 184 H x 46 D mm**, a DERIVED axis assignment.
  - Lithonia LQM: 11-3/4 x 7-5/8 x 2 in. SEARCH-ONLY.
  - Injection-moulded thermoplastic, white or black. VERIFIED [18].
  - Lithonia's LHQM sheet stresses "UV-stable resin resists discoloration". VERIFIED (Lowe's-hosted
    PDF, not a ref), which implies older housings yellowed.
- 1980s-90s signs were often incandescent or fluorescent in steel or die-cast aluminium boxes,
  deeper than LED ones (about 2.5-4 in). ESTIMATE. Wikipedia: "Early exit signs generally either
  were made of metal…". VERIFIED.
- Mounting: canopy for top, end or back (wall) mount [18].
  - Over a stair door it is usually back-mounted on the wall, centred over the opening.
  - Its bottom sits about 100-250 mm above the frame head, about **2.29-2.44 m** above the floor.
    DERIVED from 2185 mm + an ESTIMATE of the gap.
  - In corridors it is often ceiling-hung across the path instead [4][5].
  - No code mounting height was found for standard signs.
- Ageing: grime film, yellowing, cobwebs, hanging askew from the conduit [6]; red letters still lit.

### EXIT sign: Europe (ISO 7010 E001/E002)

- Pictogram geometry from [10]. Green `#237F52` = (35,127,82) as drawn. VERIFIED from the file.
  E001 and E002 are mirror images, chosen by the escape direction.
- EU Safety Signs Directive 92/58/EEC: exit signs green. VERIFIED (Wikipedia, read).
- Whitecroft [20], VERIFIED:
  - the guide dates from the change from BS 2560 "EXIT" text signs and BS 5499 to the Directive
    pictogram;
  - viewing distance = **200 x legend height** for internally lit signs, **100 x** for externally
    lit ones;
  - the new format's larger green area "will significantly reduce luminaire light output".
- 24 m box: legend about 24 / 200 = **120 mm** high. DERIVED.
- Box sizes:
  - Thorn Voyager IP65 24 m: 381 x 98 x 190 mm. SEARCH-ONLY.
  - Voyager E: 392 x 190 x 60 mm. SEARCH-ONLY.
  - The brief's 350 x 150 mm is typical of printed or photoluminescent "Fire exit" plates
    (Commons "Emergency exit UK 007" shows one over a light veneer door; viewed but not listed).
- In photo [7] the box is about **1.8:1** (width:height) and sits about 150-250 mm above the head.
  DERIVED, with perspective.
- Mounting: about 1.7-2.0 m to the sign base for wall signs; avoid more than 20° above the line of
  sight (EN 1838). Over-door boxes sit just above the head, as in [7][8]. SEARCH-ONLY for the numbers.

### Ageing in a neglected building

Neglect, as seen in the photos:
- dirt film and chipped paint on pressed steel, worst at screw heads and edges [9];
- grimy, yellowed sign housing hanging off level [6];
- stickers, debris and propped doors [8].

ESTIMATE, no source found:
- veneer worn grey and glossy at the latch edge between 0.9 and 1.2 m, where hands push;
- the clear finish worn through around the rose;
- scuffs, shoe marks and dents along the bottom 300 mm, on the push side where there is no kick plate;
- a dark oil streak down the leaf below the closer, from failed seals (see the [12] leak note);
- frame paint chipped at the strike, at hinge knuckles and at floor level (mop and cart damage);
- the sign's red or green diffuser faded, with dead pixels or lamps.

### Palette notes

Every value is a mean over a box in a 960 px Commons thumbnail, decoded with macOS `sips` to BMP.
No white balance was applied.
- Casts: [1] is warm (wall 192,181,169); [3] and [9] are warm; [4] is neutral to slightly warm.
- Metals (lever, kick plate) take the room's colour. Treat them as roughness/metalness cues, not
  albedo.
- The lit sign colours [5][7] include glow and overexposure. For an emissive texture, use the hue and
  raise brightness; for the unlit printed green, use the ISO value [10].
- If a neutral wall is wanted, a WB-corrected maple sample from [1] is about (156,126,66). DERIVED
  by scaling to the wall.

### Could not verify

- The exact meaning of the Steelcraft hinge labels (9-3/4", 10-3/8"), and therefore exact hinge
  heights. A "5, 10 and equal" rule (top hinge 5 in below the head, bottom 10 in above the floor) was
  seen only in a search summary of an Allegion KB page, attributed to NAAMM/HMMA (403 on fetch).
- LCN arm length: labels 11" (279 mm) on the hinge-side drawing and 14-1/2" (368 mm) on the
  parallel-arm drawing were read, but their meaning was not confirmed.
- Schlage Rhodes lever length (4-7/8"): listings only.
- North American sign mounting height over the door: no code text found. Lithonia LQM official sheet
  (403).
- European box dimensions from a maker's own PDF: Thorn and Acuity PDFs returned 403. BS 5266-1 and
  EN 1838 were not read.
- NFPA 101 sign letter width and spacing (2", 3/8"): not read.
- A free photograph of an abandoned *office* exit-stair door: none found on Commons. [8] is an
  abandoned bingo hall. HABS "Arlington Realty Building" (PD; an office-building lobby, date not checked,
  with the stair fire door and closer; B&W, sha1 2bd5ed67b9fa5a4a6e39047aa1a4936dafbc5d3b) is a usable extra.
- A free photo of a kick plate on such a door. The Canaan Valley NWR door (PD, USFWS) shows a new
  plate still in its protective film.
- Veneer greying, oil weeping and kick-mark patterns: no documentary source; all ESTIMATE.
- US26D hinge finish, UK FD60 54 mm, UK gap figures: SEARCH-ONLY.

## 2. The steel door (`steel_door`)
Researched 2026-11-16. Companion to `steel_door.toml`; the [n] numbers below are its `[[ref]]` order.

Status markers:
- **VERIFIED**: read on the page or in the PDF text, or seen in a rendered drawing.
- **SEARCH-ONLY**: seen only in a search-engine summary.
- **DERIVED**: computed; the working is shown.
- **ESTIMATE**: no source.

Commons SHA-1s come from the Commons API (`prop=imageinfo&iiprop=sha1|url|extmetadata`). I downloaded the original of Fire door.jpg [5], and its SHA-1 matched. When I tried the same for the Taiwan file [8], upload.wikimedia.org rate-limited me (HTTP 429), so that one is API-only.

### References

Free (8 images, all viewed, plus 1 document read):
1. [Ramada stair, bottom-landing door](https://commons.wikimedia.org/wiki/File:2020-11-05_20_33_20_Door_to_the_lobby_on_the_bottom_landing_of_the_central_stairwell_within_the_Ramada_by_Wyndham_Rochelle_Park_in_Rochelle_Park_Township,_Bergen_County,_New_Jersey.jpg). CC BY-SA 4.0, Famartin. Viewed at 960 and 1920 px, with crops. Seen from inside the stair: red-brown leaf, beige frame, wired-glass narrow lite in black trim, closer, brass kick plate and a "Lobby" plaque. The walls are painted CMU.
2. [Ramada stair, top landing](https://commons.wikimedia.org/wiki/File:2020-11-05_20_30_32_The_top_landing_of_the_central_stairwell_within_the_Ramada_by_Wyndham_Rochelle_Park_in_Rochelle_Park_Township,_Bergen_County,_New_Jersey.jpg). CC BY-SA 4.0, Famartin. Viewed, with crops of the door's top and bottom. A beige roof door on its push side, with a rim push bar, a parallel-arm closer, signs and a black sweep. Next to it is a grey leaf in a dark red frame. The landing is grey concrete with nosing tape. The same uploader posted the whole stair, floor by floor, if more angles are needed.
3. [Texas hotel stair door](https://commons.wikimedia.org/wiki/File:Texas_hotel_fire_door_stairway.png). CC BY 3.0, Achim Hering. Viewed. Shows the corridor side: 3 hinges, a beige frame, a narrow lite, a closer and a lever, plus a tactile/Braille stair sign. The leaf is wood-grain. It could be veneer or a printed finish; I could not tell whether it is steel.
4. [Set of Crash Bar Doors](https://commons.wikimedia.org/wiki/File:Set_of_Crash_Bar_Doors.jpg). CC BY-SA 4.0, Scott Brody. Viewed. Pairs of school stair doors with push bars, vertical rods, top latches, closers and narrow lites. The frame head carries an "S3" label.
5. [Fire door](https://commons.wikimedia.org/wiki/File:Fire_door.jpg). Public domain, Interiot. Viewed at full size. Off-white leaf, wired-glass (diamond mesh) narrow lite, lever on a long escutcheon.
6. [Janitor's Closet](https://commons.wikimedia.org/wiki/File:Janitor%27s_Closet.JPG). CC BY-SA 4.0, Ukelady123. Viewed. An engraved "JANITORS CLOSET" plaque with black letters on a silver face. The leaf is stainless, not painted hollow metal, and it is dented and scratched.
7. [Dark Exit](https://commons.wikimedia.org/wiki/File:Dark_Exit_(16536230456).jpg). CC BY 2.0, darkday. Viewed. Exit door of an abandoned milk factory in Brisbane, used for grime and scuff patterns. It is not a stair door, and the photo has an HDR look.
8. [Heavy steel doors, Taiwan](https://commons.wikimedia.org/wiki/File:%E8%BB%8D%E4%BA%8B%E7%94%A8%E9%80%9A%E8%A8%8A%E6%89%80%E7%9A%84%E5%8E%9A%E9%87%8D%E9%8B%BC%E9%96%80.jpg). CC BY-SA 4.0, Astraea1020. Viewed. Used only for the colour and pattern of rust on painted steel.
9. [2010 ADA Standards, ch. 7](https://www.access-board.gov/ada/chapter/ch07). U.S. federal work, public domain. Read, not sampled (`sampled = false`).

Limited (looked at and measured only):
10. [ANSI/SDI A250.8-2017 (SDI-100)](https://steeldoor.org/wp-content/uploads/2020/02/A250_8-1.pdf). I read the full PDF text.
11. [Steelcraft Technical Data Manual sec. 2, F Series frames](https://allegion.ca/content/dam/allegion-us-2/web-files/steelcraft/technical-documents/Section__2__Frames_variations_&_options_and_anchoring_systems_110553.pdf). I read the text and viewed manual p. 26, rendered as an image.
12. [Von Duprin 98/99 rim exit device](https://cdn.shopify.com/s/files/1/0562/3493/4478/files/Von_Duprin_98.99.pdf), catalogue pp. 8-9 on a reseller's CDN. Read.
13. [LCN 4040XP catalogue](https://cdn.shopify.com/s/files/1/0562/3493/4478/files/LCN_4040XP_Catalog.pdf). I read the text and viewed p. 37 (the mounting drawing) rendered.
14. [Rockwood K1050 kick plate cut sheet](https://cdn.shopify.com/s/files/1/0562/3493/4478/files/Rockwood_K1050_Cut_Sheet.pdf). Read.
15. [NGP L-FRA100 vision lite kit (Doorways Plus listing)](https://doorwaysplus.com/shop/ngp-l-fra100-steel-door-window-lite-kit-with-diamond-wire-glass-fire-rated-2284). Read through a page summary.
16. [ICC Building Safety Journal, "Stairway signage demystified"](https://www.iccsafe.org/?p=171866) (2017). Read through a page summary.
17. [Schlage ND series data sheet](https://allegion.ca/content/dam/allegion-us-2/web-files/schlage/information-documents/Schlage_ND_Series_Data_Sheet_106486.pdf). Read.
18. [HC Brands 2 x 8 in engraved sign](https://www.hcbrands.com/engraved-sign-horizontal-2-x-8). Read through a page summary.

### The leaf
- Standard opening 3'0 x 7'0 (914 x 2134 mm), 1-3/4 in (44.5 mm) thick: **VERIFIED** [10] Table 1 and sec. 1.4.
- Minimum face thickness by level: L1 20 ga 0.032 in (0.8 mm), L2 18 ga 0.042 in (1.0 mm), L3 16 ga 0.053 in (1.3 mm), L4 14 ga 0.067 in. **VERIFIED** [10] Table 2. The A250.8 appendix gives "nominal" 16 ga as 0.059 in; mills order to the low end of the tolerance (**VERIFIED** [10]).
- Cores that pass: kraft honeycomb, polystyrene, polyurethane, mineral board, vertical steel stiffeners. **VERIFIED** [10] 2.3.2.
- Full flush: one sheet per face, no seams on the faces, a full-height seam allowed on the edges. Seamless: edge seams filled, or welded and dressed smooth. **VERIFIED** [10] 2.3.1.1-2.
- Standard bevel is 1/8 in in 2 in; the narrow side of the edge meets the stop. **VERIFIED** [10] 2.3.1.3.
- Top and bottom are closed with flush or inverted channels at least 0.042 in thick. **VERIFIED** [10] 2.3.1.4. This matches the black sweep and bottom channel seen in [2].
- Steelcraft's "B" series is steel-stiffened with visible seams on the hinge and lock edges. **SEARCH-ONLY** (Steelcraft Architectural Guide; the PDF I downloaded was corrupt).
- Clearances: at most 1/8 in to the frame, undercut at most 3/4 in, 1/16-3/32 in from the face to the stop. **VERIFIED** [10] 2.1.8.
- Actual leaf size **DERIVED**:
  - Width: 36 - 2 x 1/8 = 35-3/4 in (908 mm).
  - Height: 84 - 1/8 - 3/4 = 83-1/8 in (2111 mm).
- Finish: factory rust-inhibiting primer, baked or air-dried, then a finish coat. The finish coat is applied in the field unless the doors are factory finish-painted. **VERIFIED** [10] 2.1.3-2.1.5.
  - The appendix notes that welds and grinding can "show through" the paint, more so at higher gloss. **VERIFIED** [10].
  - It also says thermal bow is reduced by a light colour on the exposed face. **VERIFIED** [10].
  - The lite-kit primers are named beige, gray and tan, plus dark bronze. **VERIFIED** [15]; names only, no colour values.

### The frame
- 16 ga (min 0.053 in) for Level 2/3 doors and 18 ga for Level 1. **VERIFIED** [10] Table 3. Steelcraft F16 is 16 ga, 0.053 in (1.3 mm). **VERIFIED** [11].
- F16 standard profile: face 2 in (50 mm), stop 5/8 in (16 mm), return 1/2 in (13 mm), except 7/16 in (11 mm) on a 5-3/4 in depth. **VERIFIED** [11], profile table and drawing.
- Double rabbet: 1-15/16 in (49 mm) on the door side and 1-9/16 in (40 mm) on the other side. Depths of 4-1/2 in and up are double rabbet; below that, single rabbet. **VERIFIED** [11].
- Soffit at the stop for a 5-3/4 in depth: 5.75 - 1.9375 - 1.5625 = 2.25 in (57 mm). **DERIVED**.
- Head: 2 in face. A 4 in head is an option for masonry. **VERIFIED** [11]. Corners are die-mitred with 4 concealed tabs (knock-down), or welded. **VERIFIED** [11]. A250.8 makes knock-down the default unless welded frames are specified. **VERIFIED** [10] 2.4.1.1.
- A 5-3/4 in depth suits a 4-7/8 in stud-and-drywall wall. An 8 in CMU stair wall would take roughly an 8-3/4 in frame or a butted profile. **ESTIMATE**: I did not check this against a sheet. It matters if the stair is block, as in [1][2].
- The frame is factory-primed with a baked-on rust-inhibiting primer to A250.10. **VERIFIED** [11].

### Hinges, lock and strike
- 3 hinges on a 7'0 leaf. Doors up to 7'6 need at least 3; taller doors need 4. **VERIFIED** [10] 3.1.5. [3] shows 3 hinges.
- Steelcraft frame hinge centrelines: top 9-3/4 in (248 mm) below the head rabbet, bottom 10-3/8 in (264 mm) above the floor, middle hinge equally spaced. Strike CL 40-5/16 in (1024 mm). **VERIFIED** [11] elevation.
- Spacing: (84 - 9.75 - 10.375) / 2 = 31.9375 in = 31-15/16 in (811 mm). **DERIVED**. This matches Steelcraft's tech manual sec. 1, which gives "2 @ 31-15/16" for 7'0 (**VERIFIED**, sec. 1 p. 19; not a numbered ref).
- A250.8 limits: top hinge CL up to 11-3/4 in from the rabbet, bottom up to 13 in from the frame bottom. Locks, latches and panic devices: strike CL 38-42 in. **VERIFIED** [10] Table 5. Text extraction joined the "Rim and Mortise Panic Devices" row to the 38-42 in row; the joining is my reading of the table layout.
- Hinges are 4-1/2 in standard, 5 in optional. Leaf thickness is 0.134 in (standard weight) or 0.180 in (heavy). **VERIFIED** [11]. Hager BB1279 4-1/2 x 4-1/2: 5-knuckle, ball bearing, 0.134 in, US26D. **SEARCH-ONLY**.
- Lever lock (Schlage ND, cylindrical): rose 3-7/16 in (87 mm), backset 2-3/4 in (70 mm), strike 1-1/4 x 4-7/8 in. **VERIFIED** [17]. Rhodes lever length 4-7/8 in: **SEARCH-ONLY** (retailer listings disagree on projection).
- On the door: cylindrical lock CL 40-5/16 - 3/4 = 39-9/16 in above the door bottom (**DERIVED**). Steelcraft sec. 1 states the same figure (**VERIFIED**, not a numbered ref).

### Exit device (push bar), stair side
- Von Duprin 99 rim device. **VERIFIED** [12] for all of these:
  - Length: 3 ft for 2'4-3'0 doors.
  - Centreline: 39-13/16 in (1011 mm) above the floor.
  - Centre case: 8 x 2-3/4 x 2-3/8 in (203 x 70 x 60 mm).
  - Mechanism case: 2-1/4 x 2-1/4 in (57 x 57 mm).
  - Projection: 3-13/16 in (97 mm) at rest, 3-1/16 in (78 mm) pushed.
  - Latch: 3/4 in throw. Strike: 299, dull black.
  - The 99 has a grooved case; the 98 is smooth.
  - Finishes include US26D, US28, 313 and 315.
- Photo check, **DERIVED** from [2] (1920 px): door top y=260, bottom y=1050, so 790 px for about 83-1/4 in. Bar centre at y=662 is 388 px above the bottom, which gives about 40.9 in above the door bottom and about 41.6 in above the floor. That is consistent with 39-13/16 in, given the upward camera angle.
- The bar goes on the side people push to leave. The photos show levers on the pull side ([1], [3], [5]) and bars on the push side ([2], [4]). I did not check the code text for which doors need panic hardware.

### Closer
- LCN 4040XP, regular arm on the hinge (pull) side. **VERIFIED** [13] drawing:
  - Body 12-1/4 in (311 mm) long, projecting 2-1/4 in (57 mm) from the door face.
  - Arm reaches 11 in (279 mm) at 90 deg.
  - The body starts 5/8 in from the hinge-side line.
  - The shoe dimension reads "10-7/16 in / 625 mm". 10-7/16 in is 265 mm, so the metric figure is probably a typo.
- Body height: in the drawing, 12-1/4 in = 283 px and the body is 80 px tall, so about 3.46 in. **DERIVED**. This matches the 3-1/2 in (89 mm) callout.
- Finishes: 689 Aluminum is standard; 690 statuary bronze, 691 light bronze, 693 black, 695 dark bronze and 696 brass are options. **VERIFIED** [13].
- Mountings: hinge side (pull), top jamb (push), parallel arm (push). **VERIFIED** [13]. [2] shows a parallel arm on the push side. [1] and [3] show regular arms on the face where the hinge knuckles show (the pull side). So the door in [3] swings into the corridor.

### Kick plate, vision lite, signs, plaque
- Kick plate (Rockwood K1050). **VERIFIED** [14]:
  - 0.050 in thick, in aluminium, brass, bronze or stainless.
  - Push side: door width less 2 in. Pull side: door width less 1-1/2 in.
  - All edges bevelled; #6 x 5/8 in oval-head screws.
  - NFPA 80 note: no label is needed when the plate's top is 16 in or less above the door bottom.
  - A 34 in wide plate on a 36 in push side is **DERIVED**. Retailers list 10 x 34 and 12 x 34 in plates (**SEARCH-ONLY**).
  - In [1] the plate measures about 10 in high: 113 px against about 11.2 px/in vertically (930 px of door for 83 in). **DERIVED**, roughly +-1 in.
- Vision lite kit (NGP L-FRA100). **VERIFIED** [15]:
  - Visible glass 4x25, 5x20, 6x30 or 10x10 in.
  - 18 ga cold-rolled steel frame with mitred, welded corners.
  - Diamond wire glass, 3/16, 1/4 or 5/16 in.
  - The listing itself says the kit does not meet IBC 2006+ rules for doors.
  - 4 x 25 = 100 sq in (**DERIVED**). That is the usual cap for fire-protective glazing in 60/90-min doors: CDF Distributors' blog (VERIFIED, not numbered) says "100 square inches (maximum dimension 10 inches)". The 10 in figure contradicts the 4x25 and 5x20 kits that are sold, so it is doubtful.
  - [5]: the glass is 114 x 700 px, an aspect of 6.1:1, which fits 4 x 25 in (6.25:1). The trim is about 35 px a side, about 1-1/4 in. The wire diamonds repeat about every 29 px, about 1 in across. All **DERIVED** on the 4 in assumption.
  - [1]: about 5 x 23 in glass and 8 x 27 in over the trim. **DERIVED**, +-15%, from mixed horizontal and vertical scales (13.2 and 11.2 px/in).
- Stairway ID sign inside the stair: at least 18 x 12 in, at each floor landing of exit stairs connecting more than 3 stories. Content:
  - the floor level (largest text);
  - the level of exit discharge and the direction to it;
  - the stair designation ("Stair A");
  - the stair's extent;
  - whether there is roof access.

  The bottom edge is about 5 ft above the floor (the article's guidance, not a code limit). Self-luminous or photoluminescent where luminous path markings are required. **VERIFIED** [16]. The section number is 1023.9 in recent IBCs (**SEARCH-ONLY**; one checklist cites 1023.10).
- Tactile floor sign beside the door, on the latch side: **VERIFIED** [16] ("VRB adjacent to each door on the latch side").
- ADA tactile sign rules. **VERIFIED** [9]:
  - The lowest tactile baseline is at least 48 in (1220 mm) above the floor; the highest at most 60 in (1525 mm).
  - An 18 x 18 in clear floor space beyond the door swing.
  - Characters uppercase, raised at least 1/32 in, 5/8-2 in tall.

  A common tactile level-sign size of 2.875 x 7.875 in is **SEARCH-ONLY**.
- Engraved plaque: 2 x 8 in, 1/16 in (1.6 mm) plastic. Engraving cuts away the top layer to show the core colour. The most popular pair is black with white letters. **VERIFIED** [18]. 2 x 8 and 2 x 10 sizes, "2-ply" and 0.063 in ABS with an adhesive back are **SEARCH-ONLY** (Staples, Quill, McMaster). Brown with white letters was not confirmed.
  - [6]: the plaque is about 4.4:1 (355 x 80 px at 1920). **DERIVED**.
  - [1]: the brass "Lobby" plaque is about 10 x 4 in. **DERIVED**, +-15%.
- Fire label: on the hinge edge or the frame. Paint must not cover it. **VERIFIED**: SDI-124 (not numbered) says "Certification labels present shall not be painted over during any repainting."

### Palette (all photo-sampled except one)
Method: ffmpeg crops of the 1920 px Commons thumbnails, then an area-average to 1 px in sRGB. Values include the scene's lighting and white balance. [2] is warm (its white CMU reads 235,219,193), [5] has a yellow-green cast, and [8] is overcast. Correct for white balance before using any value as an albedo.
- **Leaves:**
  - red-brown 50,23,14 [1]
  - beige 161,133,90 [2]
  - grey 76,68,52 [2] (about 76,73,63 after scaling by the wall's white)
  - near-black brown 42,42,41 [4]
  - putty 172,162,127 [5]
  - grimy off-white 93,85,72 [7]
- **Frames:** beige 194,162,120 [1] and 235,203,151 [3]; dark red 42,18,12 [2]; slate 49,46,43 [4].
- **Hardware:**
  - push bar 148,133,108 (warm light) [2] and 172,181,181 (cool light) [4]
  - brass kick plate 164,129,73 [1]
  - bronze closer 152,126,76 [1]
  - satin chrome escutcheon 79,78,57 [5] (cast, reads dark; prefer a standard US26D value)
  - black sweep 29,23,17 [2]
  - grimy kick plate 21,17,11 [7]
- **Signs:** stair sign grey 175,170,172 [3]; plaque silver 155,149,122 [6]. The plaque black 24,24,24 [18] is an **ESTIMATE**: the source names the colour but gives no value.
- **Wear:** worn sill paint 132,113,81 [2].
- **Rust** [8]:
  - dark rust on the frame 64,45,36
  - bloom through paint 149,105,87 (mean of the 10% most-orange pixels; the single most-orange pixel is 187,122,84)
  - mixed scale 121,97,78
  - streaked grey paint 135,133,148
- Not sampled: a neutral grey enamel or primer. Every grey sample I found was under a warm cast.

### Ageing (what the photos show, and where)
- **Bottom of the door** [2]:
  - a black sweep strip with screws
  - a dirt line along the bottom
  - dark scuffs on the lower 12 in of the leaf
  - the sill or threshold below worn through to lighter layers, with chipped edges
- **Lower leaf** [7]: hand smears, vertical drips and boot scuffs, and a kick plate dulled to near-black. [6]: dents and long scratches on the leaf face.
- **Rust** [8] starts at the frame edges and the bottom, then blooms through the paint in spots and runs down in streaks. For corridor doors, rust at the bottom edge and the hinge side is plausible: CDF Distributors (not numbered) says chips should be repaired "to prevent rust formation". I have no photo of a rusted hollow-metal stair door bottom. **ESTIMATE** for the exact placement.
- **Closer oil**: SDI-124 lists "fluid leakage" among closer defects (**VERIFIED**). I found no photo of an oil streak.
- **Sticker residue and cart scuffs**: no photo found. The cart and kick-plate link is from CDF ("Kick plates ... protect the bottom rail from foot traffic and cart damage"). **ESTIMATE** for the look.
- **Taped notices and stickers** near the door: seen on the wall in [1]. Signs fixed straight to the leaf: [2].

### Other sources read (not numbered)
- [Steelcraft TDM sec. 1](https://allegion.ca/content/dam/allegion-us-2/web-files/steelcraft/technical-documents/Tech_Data_Manual_Section__1__General_Information_110552.pdf):
  - Door nomenclature: 18 ga = 0.042 in, cylindrical lever prep "61L", narrow lite "N".
  - 3 hinges standard on 6'8-7'6.
  - A comparison table of hinge and strike locations across Steelcraft, Ceco, Curries, Mesker, Republic and others. Curries puts the strike at 40 in, Ceco at 41-13/16 in, Pioneer at 38 in.
- [SDI-124](https://steeldoor.org/wp-content/uploads/2020/02/SDI_124.pdf): maintenance (closer fluid leakage, repainting, labels).
- [CDF: vision panels](https://www.cdfdistributors.com/blog/post/vision-panel-fire-rating-requirements-commercial-doors) and [CDF: maintaining metal doors](https://www.cdfdistributors.com/blog/post/cleaning-maintaining-commercial-metal-doors).
- [Commons: Fire door label](https://commons.wikimedia.org/wiki/File:Fire_door_label.jpg) (CC BY-SA 3.0, Ben Schumin, viewed). A Steelcraft 1-1/2 h (B) label, oval with 2 rivets, on the frame head, painted over at the edges. A good decal reference; left out to keep the count down.
- Commons, viewed but not used: Panic bar.jpg (rim device close-up, CC BY-SA 3.0); Door closer.jpg (PD, closer on a stair door); LumAware stairwell (red stair door, CC BY-SA 4.0, promotional).

### Could not verify / doubtful
- Grey enamel: no free photo of a grey hollow-metal stair door in neutral light. No maker publishes RGB values for its primer or prefinish colours (I checked none beyond the NGP names).
- No free photo of rust at the bottom of a hollow-metal stair door or frame, and no closer oil streak, sticker residue or cart-scuff close-up.
- No free photo of an abandoned building's stair door. [7] is an exit door in an abandoned factory.
- Panic-device height: VD gives 39-13/16 in, and A250.8 puts it in the 38-42 in strike range (my reading of the table layout). The photo derivation gives about 41-42 in, with perspective error.
- The "max dimension 10 in" for 100 sq in lites (CDF) conflicts with the 4x25 and 5x20 kits that are sold. NFPA 80 text not read.
- Wired glass is restricted for human-impact locations in new work ([15], CDF). It is period-correct for older stairs only.
- Engraved plaque "two-ply" and brown/white colour: SEARCH-ONLY. The 2 x 8 x 1/16 in size and black/white pair are VERIFIED [18].
- Leaf finish in [1] and [3]: [3] is wood-grain (veneer or print). [1] looks painted steel but is not confirmed.
- Frame depth for CMU stair walls (8-3/4 in): ESTIMATE.
- Steelcraft B-series edge seams, Hager hinge data, Rhodes lever length and the 2.875 x 7.875 in tactile level sign: SEARCH-ONLY.
- Reference count is 18 (9 free, 9 limited), above the 10-14 aim, because each hardware item has its own maker sheet. Refs 7, 15 and 17 are the easiest to drop.

## 3. The hermetic door (`hermetic_door`)
Researched 2026-11-16. The reference numbers [n] match the `[[ref]]` order in `hermetic_door.toml`.
Status markers:
- **VERIFIED**: I read it on the page or measured it on a drawing myself.
- **SEARCH-ONLY**: I saw it only in a search summary.
- **DERIVED**: computed from other figures (working shown).
- **ESTIMATE**: measured by proportion in a photo, with an assumed size; no source gives it.

### Terms
- **ЗГД / ДЗГ**: защитно-герметическая дверь, a door that resists blast and seals against gas.
- **ГД / ДГ**: герметическая дверь, a door that seals only; lighter.
- **ДУ-<class>-<n>**: the unified series designation. The Roman numeral is the shelter class (I is the strongest), e.g. ДУ-IV-2. The series is 01.036-1 [12].
- Makers say the protective and the plain hermetic doors are built the same way and differ in steel thickness, leaf thickness and mass (protivogaz.com/pages/dveri.html, not numbered: SEARCH-ONLY plus a fetched summary).

### References (all images viewed by me, at thumb size 640-1920 px unless noted)
1. **Germa-1.jpg**: a grey door with a red **4-spoke wheel**, open, Bunker-703 shaft (ЧЗ-703), Moscow. CC BY-SA 4.0. Viewed; wheel and leaf crops made.
2. **Door DG-3.JPG**: a cream ДГ-3 door with a red **3-spoke wheel** and stencils, Strategic Missile Forces Museum, Ukraine. CC BY 3.0. Viewed; door crop made.
3. **Underground Moscow museum p01**: a red-brown 'ГЕРМОДВЕРЬ (1)' door with **4 lever clamps** and white arrows. CC0. Viewed.
4. **Underground Moscow museum p52**: the inside face of a large leaf (rib grid, seal channel, red levers, '№1'), a green-grey frame, barrel hinges. CC0. Viewed; crops of the leaf edge and hinges made.
5. **Rumyantsev mansion гермодвери**: a red-brown leaf and frame shown free-standing, with 4 L-levers. CC BY-SA 4.0. Viewed.
6. **Таганский ЗКП герметическая дверь**: green doors in a green passage, with a red wall number (Bunker-42). CC BY-SA 3.0. Viewed (1024 px original).
7. **SMF museum, heavy door gets opened**: a cream 'ДЗГ-1' door with red warning stencils and a man for scale. CC BY 3.0. Viewed.
8. **Pervomaysk missile base, ДЗГ**: a corridor of two open ДЗГ doors in series (an airlock), with rust chips. CC BY-SA 2.0. Viewed.
9. **Nh schrony 018**: an abandoned shelter door in Nowa Huta, Poland, rusted, with lever clamps. CC BY-SA 4.0. Viewed (underexposed).
10. **Бывшее бомбоубежище завода**: 'УБЕЖИЩЕ 1' lettering on a factory shelter facade, Petrozavodsk. CC BY-SA 4.0. Viewed.
11. **Приказ МЧС N 583, Правила эксплуатации ЗС ГО** (files.stroyinf.ru). An official act, which is not copyrightable under ГК РФ 1259 п.6. Read (`sampled = false`).
12. **ОЗОЗС catalogue, exp-plant.ru/pages/dveri.html**: the type table plus series drawings. All rights reserved. Table read; four drawings viewed and measured.
13. **БАЛАМА, balama.ru/products/germodver/**: a maker's text (ДУ-I-7). All rights reserved. Read; quotes taken.
14. **Химкомплектзащита, hkz.ru ДУ**: a maker's text on the parts. All rights reserved. Read; quotes taken.
15. **Elesa DIN 950 datasheet (PDF)**: generic spoked handwheels. All rights reserved. Rendered and read.

All SHA-1s were read from the Commons API (`prop=imageinfo&iiprop=sha1|url|extmetadata`). They were not recomputed locally, because upload.wikimedia.org refused to serve originals to this client.

### Leaf
- Standard openings: 600x1600, 800x1800, 800x2000, 1200x2000 (hinged), 1800x2400 (sliding) [12]. **VERIFIED** (exp-plant table; the same table is on go-zaschita.ru and protivogaz.com).
- The 1200x2000 leaf is larger than its opening. ДУ-IV-2 leaf **1266 x 2066** [12] **VERIFIED** (drawing). ДУ-III-5 **1310 x 2100**, ДУ-II-2 **1316 x 2106** [12] **VERIFIED** (the ДУ-II-2 drawing is low-resolution; I read "1316" with moderate confidence).
- Lap over the opening for ДУ-IV-2: (1266-1200)/2 = 33 mm per side, and (2066-2000)/2 = 33 mm [12]. **DERIVED**.
- Construction: a face plate (полотно) with **channel ribs** welded on the inside. Section A-A of ДУ-IV-2 shows C-section ribs; ДУ-II-2 / ДУ-III-5 show a box leaf with 6-7 rib cells [12]. **VERIFIED** (drawings). Photo [4] shows a **4 x 4 cell** rib grid on a large leaf, and catalogue photo f2532 [12] shows horizontal ribs with a central gearbox. Makers: "сварено из стального листового и профильного проката" [13] **VERIFIED**.
- Leaf thickness (plate plus ribs): **not given anywhere I could read.** The drawings are schematic. The horizontal 318 mm dimension and the vertical 2000 mm dimension give two different scales (about 1.2 vs 2.7 mm/px), so the leaf depth measures between about 95 and 200 mm. **ESTIMATE: 100-150 mm box depth for a class IV door**, deeper for class I-II. Overall depths including the gear: ДУ-IV-2 **318**, ДУ-III-5 **388**, ДУ-II-2 **440 mm** [12] **VERIFIED**. Other figures: ДУ-III-2 overall 1400x2200x**330**, ДУ-IV-6 841x1870x**205** [12] **VERIFIED** (table). The face-plate steel thickness is **not found**.
- Masses [12] **VERIFIED**: ДУ-IV-2 (1200x2000) **403 kg**; ДУ-IV-3 (800x1800) 325 kg; ДУ-III-5 673 kg; ДУ-II-2 850 kg; ДУ-I-8 890 kg. Sources conflict: go-zaschita.ru lists ДУ-III-2 at 456 kg and ДУ-IV-3 at 287 kg, and protivogaz's text gives ДУ-IV-2 as 320 kg (SEARCH-ONLY plus a fetched summary). [13] gives ДУ-I-7 (800x1800) as **620 kg**, while the [12] table gives 745 kg. Masses vary by maker.
- Install height: "на высоту 150 мм от уровня чистого пола" [12] **VERIFIED** (page text). This is the raised sill / threshold that you step over.

### Frame (коробка / комингс)
- ДУ-IV-2 frame outer **1416 x 2216** [12] **VERIFIED**. The band round the opening is (1416-1200)/2 = **108 mm** per side [12] **DERIVED**. ДУ-III-5 / ДУ-II-2 frame **1536 x 2336**, giving a 168 mm band [12] **VERIFIED / DERIVED**.
- Section: "рама, которая сварена из углового проката" [13] **VERIFIED**. The Б-Б sections show an angle or channel flange that stands proud of the wall face (dimensioned "60" deep and "80" wide on ДУ-IV-2), with the seal pressed against it. Those two figures are read off a schematic, so treat them as **VERIFIED labels with an uncertain meaning**.
- Anchoring: "стальная коробка приваривается к закладной арматуре проема, отверстия запениваются" [13] **VERIFIED**. The frame is welded to rebar embedded in the concrete opening. Photos [1][4][6] show the frame flush with the wall, or standing a little proud, painted the door colour.
- Frame corners are rounded on some doors ([8] **VERIFIED** viewed; [4] leaf corners rounded).

### Seal (уплотнитель)
- Material: porous (sponge) rubber, "уплотнителем из пористой резины, расположенным по периметру полотна" [14] **VERIFIED**.
- Location conflict: [14] puts it on the **leaf perimeter**; [13] says "монтирующимися по контуру коробки" (on the **frame**). Photo [4] shows a dark strip in a channel round the leaf perimeter, with rounded corners (**VERIFIED** viewed). The ДУ-IV-2 Б-Б section shows hatched seal blocks at the leaf edges [12]. **Use: a channel on the leaf's inner perimeter with a black rubber strip, pressing on the frame flange.** Seal section size: **not found**.
- The rules forbid painting the rubber: "Не допускается окрашивать резиновые детали уплотнения" [11] §3.2.10 **VERIFIED**. So in game the seal should stay black or dark grey while everything round it is painted.

### Closing gear
Two families, both real:
1. **Lever clamps (задрайки / клиновые затворы)** on the leaf edges, each a lever on a boss that turns a wedge onto the frame.
   - [3]: **4 levers**, 2 near the top and 2 near the bottom, with white arrows marking the 0 / 3 (open / closed) positions. **VERIFIED** (viewed).
   - [5]: 4 L-levers, 2 per vertical edge at about 20% of the height from the top and the bottom. **ESTIMATE** by proportion.
   - Lever about 250-300 mm on a 60-80 mm hex boss. **ESTIMATE** (from [3], assuming the leaf is about 0.9 m wide).
   - [6][8][9] show further lever doors. The rules require that "затворы должны прижимать полотно примерно с одинаковым усилием" [11] §4.2.4 **VERIFIED**.
2. **Central gear (ДУ series)**: "конический редуктор, винтовые тяги с клиньями и двумя штурвалами (рукоятками)", located on the inside and operable from both sides [14] **VERIFIED**. The drawings show the gearbox at the leaf centre (about mid-height) with rods to **2 wedges, top centre and bottom centre** [12] **VERIFIED**. On the ДУ drawings the operator is a two-arm handle bar; photos [1][2] show a **round wheel** instead. Wedge travel **85 mm**; max handle force **2 kg** [13] **VERIFIED**. go-zaschita.ru gives 15 kg to dog the door and 10 kg to swing it, with 15 s to open or close (fetched summary).
- Both types have a **blocking device** (блокировочное устройство) and a **pull handle** on the closing side [12] **VERIFIED** (drawing legend; the DG-3 handle is visible in [2]).

### Handwheel (штурвал)
- [1]: **4 spokes**, a round rim, a hub with a nut, painted red; the shadow shows it stands well proud of the face (roughly 80-120 mm, **ESTIMATE**). Rim diameter: the wheel spans 0.206 of the leaf height at its position (116 px of about 562 px, interpolated along the perspective). For a 2.0-2.1 m leaf that gives **about 400-430 mm** (**ESTIMATE**). Rim section is about 6% of the diameter, i.e. **about 25 mm** (**ESTIMATE**).
- [2]: **3 spokes**, red, with stencilled "ОТКР" (left) and "ЗАКР" (right) arrows over it. The wheel is 146 px against a 355 px leaf width, a ratio of 0.41. The leaf width is unknown, so I give it as **about 350-400 mm** (**ESTIMATE**).
- Generic spoked handwheels, DIN 950 [15] **VERIFIED**: the d1 = 250 mm wheel has a rim section b = **26**, hub d3 = **45**, hub length l1 = **28**, overall dish l2 = **50 mm**, **5 spokes**. d1 of 200 and under has 3 spokes. 315, 400 and 500 mm are special sizes. A Ganter row for d1 = 400 reads d3 65, b 32, l1 38, l2 63, 5 spokes (**SEARCH-ONLY**: from a search snippet; the PDF host refused me).
- Ship doors: Soviet ОСТ 5.2256-78 sets a 40 kgf maximum force on a clamp handle and 5 s to dog (**SEARCH-ONLY**). Ship doors "с центральным задраиванием" exist, but **no wheel diameter was found** for them.
- **Modelling call**: a 400 mm rim of 25-30 mm round or oval section, 3 or 4 spokes (5 if following DIN at 400 mm), a 60-70 mm hub with a nut, standing 80-120 mm off the face, at about 1.0-1.1 m above the floor. The diameter and height are ESTIMATES.

### Hinges
- **2 hinges** on the hinge side [12] **VERIFIED**.
  - ДУ-IV-2: 1400 mm apart, the lower 333 mm above the frame bottom, so the upper is 1733 mm up (**DERIVED**); a 10 mm gap between knuckle halves.
  - ДУ-III-5: 1580 apart, lower at 468. ДУ-II-2: 1400 apart.
- The hinges are external and heavy: blocks bolted to the frame, with an arm to the leaf. The ДУ-II-2 overall width is 1656 mm, against a 1536 mm frame, because of the hinge blocks [12] **VERIFIED**. In ДУ-II-2 / ДУ-III-5 they are the boxed brackets beside the frame.
- Photo [4]: barrel knuckles welded between plate cheeks, with a **pin protruding** about 0.3-0.5 of the barrel diameter. **VERIFIED** viewed; **sizes ESTIMATE**, roughly a 100-150 mm barrel and a 50-60 mm pin.

### Markings
- Door number: "Дверь N 1" in **white paint on both faces** [11] §6.2.2 **VERIFIED**. Photos show 'ГЕРМОДВЕРЬ (1)' in white [3], '№1' on a rib [4], and red numbers on walls [6].
- Entrance sign: at least **50 x 60 cm**, white field, black letters 3-5 cm high with a 0.5-1.0 cm stroke. It gives the inventory number, the owner, and where the keys are [11] §6.2.1 **VERIFIED** (zakonbase.ru/content/part/292684).
- Route arrows: **50 x 15 cm**, white, "УБЕЖИЩЕ" and the distance in metres [11] §6.2.3 **VERIFIED**.
- Facade lettering 'УБЕЖИЩЕ 1' in black sans-serif [10] **VERIFIED** viewed.
- Stencils seen on real doors:
  - 'ГЕРМОДВЕРЬ' [3]
  - 'ДЗГ-1 / ВНИМАНИЕ! / НЕ СТОЙ В СЕНТОРЕ ДВЕРИ' (sic) [7]
  - 'ДГ·3 / ПРИ ОТКРЫТЫХ ДЗГ 1,2 НЕ ОТКРЫВАТЬ!' and a box 'Рег.№ 24/028 / Р.раз. 250кгс / Не более 3-х чел. / Ср.оч.осв.' [2] (read from a 960 px thumb; small text, moderate confidence)
  - 'ЗАКРЫТО / ОТКРЫТО' with red triangles on a shutter (File:Tight_door.jpg, PD, viewed, not numbered).
- **Maker's plates: none seen and none documented.** A cast or riveted plate is plausible but **unverified**.

### Paint colours
- Rule: "в серый - ЗГД, ГД, ставни, ворота, КИДы", painted with synthetic paints [11] §3.2.10 **VERIFIED**. **Grey is the regulation colour** (post-2002 rules).
- Factory primer: "грунтом ГФ - красно-коричневого цвета" [13] **VERIFIED**. This is the red-brown primer coat. Many museum and old doors are red-brown overall ([3][5]).
- In practice: grey [1], green-grey or khaki [4], green to match the walls [6], cream or ivory in missile posts [2][7][8], red-brown [3][5]. Wheels and levers are often picked out in red ([1][2][3][4]).
- Palette values in the TOML are photo samples (patch means, filtered by hue or brightness), taken under museum, tungsten or flash light. They are labelled as photo samples. Warm-lit samples ([2][3][7]) read orange; [8] is the most neutral cream. **No colour standard (RAL / ГОСТ shade) was found for the grey.**

### Ageing (from the photos, viewed)
- Paint chipped to rust along the frame edge where the leaf strikes, and round the hinges [8][9].
- Rust over the whole top and side edges of a leaf left in the damp [9].
- Pale ochre drip streaks running down the face from above [1].
- Thick multiple coats with brush drips and sags (red-brown over a dark undercoat) [5][2].
- Worn bare steel on hinge pins and lock bosses [4][8].
- Peeling plaster and limewash on the concrete reveal round the frame [1].
- A perished, cracked seal is **not seen clearly in any free photo**: [4] shows the strip intact, [9] is too dark. **Unverified.**

### Places
- Basement or industrial shelter entrance: [10] (facade), [9] (abandoned passage), [1] (shaft door with a concrete reveal).
- Corridors and airlock pairs: [6] (two doors in series in a green passage), [8] (a two-door airlock corridor).
- Not used but viewed: Taganka 'внутренний КПП' (a green corridor with a grey door, CC BY-SA 3.0), Evak.jpg (a corridor of Bunker-703, CC BY-SA 4.0), and a Donetsk 2020 photo with a painted 'БОМБОУБЕЖИЩЕ' wall stencil (CC BY-SA 3.0).
- No free photo found of a **residential (khrushchyovka) basement** shelter door specifically.

### Samosbor
- The Samosbor setting is user-created (a 2ch origin) "без единого автора, канона" (igm.gg summary, **SEARCH-ONLY**). Hermetic doors appear in it as a cell's protection. **No canonical description of the door was found**, so the game's door rests on the real references above.

### Could not verify
- Leaf **thickness** and face-plate **steel thickness** (no readable figure; the drawings are schematic).
- **Seal** cross-section size and its exact seat (leaf vs frame: the makers disagree, [13] vs [14]).
- **Wheel rim diameter** on a real Soviet hermetic door. Only estimates from [1][2]; the DIN 400 mm row is SEARCH-ONLY.
- Number and placement of lever clamps as a **standard**. Only seen in photos (4 is common; series ДУ uses 2 central-driven wedges).
- **Maker's plate** design. The shade of the regulation grey.
- A perished, cracked seal and a residential-block basement entrance in a free photo.
- Masses differ between makers (e.g. ДУ-I-7: 620 [13] vs 745 [12]).
- The SHA-1s are as reported by the Commons API, not re-hashed locally.

## 4. The lift doors (`lift_doors`)
The subject is a passenger lift's landing entrance seen from the corridor (1980s-2000s office): two centre-opening
stainless (or painted) panels in a landing frame, the sill, the hall call station and the lantern or indicator. The
notes also cover how the entrance ages, how a forced one fails, and how a dead one is taped off.

Status markers: **VERIFIED** means read on the page or document. **SEARCH-ONLY** means seen only in a search-result
summary. **DERIVED** means computed, with the working shown. **ESTIMATE** means there is no source.
Ref numbers [n] match the order of the `[[ref]]` entries in `lift_doors.toml`.

### References

Free (Wikimedia Commons). Each SHA-1 was read from the Commons API (`prop=imageinfo&iiprop=sha1|url|extmetadata`).
I tried to download the originals to re-hash them locally, but upload.wikimedia.org answered HTTP 429, so the hashes
are the API values only. I viewed every image as a Commons thumbnail (960 px; refs 1, 2 and 4 also at 3648-3840 px).

1. **Hotel Sun Queen 3F elevator door** (CC BY-SA 4.0, Solomon203)
   https://commons.wikimedia.org/wiki/File:Hotel_Sun_Queen_3F_elevator_door_20191111.jpg. Viewed.
   - Frontal view of a closed centre-opening hairline door with a narrow stainless frame and head.
   - The hall station is a separate faceplate on the wall: amber indicator on top, two small square buttons below.
   - The floor tiles run into the reveal, and the jamb returns and head soffit are visible as darker bands.
   - Hotel, not office, but the entrance is the generic one.
2. **BankTaiwan Securities 1F elevator** (CC BY-SA 4.0, GaCush VonmaHao spko)
   https://commons.wikimedia.org/wiki/File:BankTaiwan_Securities_1F_elevator_20190815.jpg. Viewed.
   - Office headquarters ground floor. Centre-opening stainless doors (halves 352/348 px at 3648 px).
   - Wide stainless transom with a green 7-segment floor indicator, star "1" plate on the jamb.
   - Lit by fluorescent tubes. The finish is a fine non-directional texture with smudges, and a red poster reflects in it.
3. **Elevator hall ready to be demolished** (CC BY-SA 2.0, Mzximvs VdB)
   https://commons.wikimedia.org/wiki/File:Elevator_hall_ready_to_be_demolished_(10686084925).jpg. Viewed.
   - Former BACOB bank headquarters in Brussels, Nov 2013. A lobby of six entrances with no doors visible: every
     opening is black.
   - Stone-clad jambs on plinths, debris, one window. Watermarked.
4. **Rouses Market parking-garage elevator out of order** (CC BY-SA 4.0, Infrogmation)
   https://commons.wikimedia.org/wiki/File:Rouses_Market,_Baronne_Street_New_Orleans,_May_2026_-_Parking_garage_elevator_out_of_order.jpg. Viewed.
   - Centre-opening No.4 brushed stainless door in a wide stainless frame. A paper "OUT OF ORDER" sheet is taped to
     the right jamb at about shoulder height, and the up/down lantern arrows are on the same jamb.
   - The panels are visibly wavy (oil-canning), streaked and scuffed low down, and the sill nose is grimy.
5. **Vandalized elevator in Sham Shui Po station** (CC BY-SA 4.0, Owennson)
   https://commons.wikimedia.org/wiki/File:Vandalized_elevator_in_Sham_Shui_Po_station.jpg. Viewed.
   - The doors are gone. Four sagging strips of salmon-red barrier tape cross the opening, fixed at each jamb with
     darker tape patches, and one printed notice hangs on the strips. Hong Kong MTR station, 2020.
6. **Elevator door with occupancy limit sign, Motel 6 Oceanside** (CC BY-SA 4.0, Xnatedawgx)
   https://commons.wikimedia.org/wiki/File:Elevator_door_with_occupancy_limit_sign,_Motel_6_Oceanside,_CA_2020-11-22.jpg. Viewed.
   - The frame and a single side-sliding panel are painted cream. A notice is fixed with blue tape.
   - Floor plates sit on both jambs. Scrapes run along the bottom ~150 mm of the panel, the strike jamb edge is
     chipped, and the sill is dark.
7. **Elevator button (7209336446)** (CC BY 2.0, Yuya Tamai)
   https://commons.wikimedia.org/wiki/File:Elevator_button_(7209336446).jpg. Viewed.
   - A narrow hairline faceplate with an amber dot-matrix "3" and arrow, and one round call button.
   - The button's cap is missing: the lit yellow-orange lamp shows through the round hole.
8. **1991 ADA Accessibility Guidelines, 4.10 Elevators** (US federal work, public domain; `sampled = false`)
   https://www.access-board.gov/adaag-1991-2002.html. Read on the page.

Limited (looked at and measured only):

9. **ISO 4190/1-1980, Table 1** (iTeh preview)
   https://cdn.standards.iteh.ai/samples/9962/909cde1184fc464c9410a0d301170809/ISO-4190-1-1980.pdf.
   I rendered page 6 to an image and read the table.
10. **KONE MonoSpace 4 DX Core & Pro planning guide**
    https://www.kone.co.uk/Images/KONE-MonoSpace-4-DX-Core-and-Pro-Planning-Guide-GBIR_tcm45-139450.pdf. Read the text.
11. **Mitsubishi NexWay product guide**
    https://elevator.mitsubishi-electric.vn/documents/43/01_NexWay_Product_Guide.pdf. Read the text; it has no fixture sizes.
12. **TK Elevator / Vertical Express, Traditional Entrance Installation Manual** (2021)
    https://shop-us.tkelevator.com/media/download_files/component_manuals/traditional_entrance.pdf.
    Read the text and viewed the rendered Fig. 2 (sill profile).
13. **NY State OGS MasterSpec 142821, Elevator Hoistway Entrances**
    https://online2.ogs.ny.gov/dnc/masterspec24/docs/Division14ConveyingEquipment/142821.0ElevatorHoistwayEntrances.docx. Read the text.
14. **TK Elevator Series 50 landing fixtures** (EOX brochure)
    https://digital.brochure.tkelevator.com/brochure/eox1b/series-50-landing-fixtures/. Read via fetch.
15. **Technical Safety BC incident report II-952859-2019** (#16111)
    https://www.technicalsafetybc.ca/regulatory-resources/incident-investigations/elevator-car-and-hoistway-door-sustained-damage-due-impact-motorized-scooter.
    Read the PDF text and viewed photos 3-5.

### The opening and the panels

| Figure | Value | Status / source |
|---|---|---|
| Office lift 630 kg and 800 kg: door | 800 x 2000 mm, centre-opening | VERIFIED [9] Table 1 |
| Office lift 1000, 1250 and 1600 kg: door | 1100 x 2100 mm, centre-opening | VERIFIED [9] |
| 630 kg car (W x D x H) / well | 1100 x 1400 x 2200 / 1800 x 2100 mm | VERIFIED [9] |
| 1000 kg car / well | 1600 x 1400 x 2300 / 2400 x 2300 mm | VERIFIED [9] |
| 1250 kg car / well | 1950 x 1400 x 2300 / 2600 x 2300 mm | VERIFIED [9] |
| Clear widths for a 630 kg car (1100 x 1400), centre-opening | 800 / 900 / 1000 mm | VERIFIED [10] |
| Clear widths for 1000-1150 kg cars | 900 / 1000 / 1100 mm | VERIFIED [10] |
| Door heights | 2000 / 2100 / 2200 / 2300 mm | VERIFIED [10] |
| Raw wall opening, centre-opening frame door | clear width + 300 mm | VERIFIED [10] (900 -> 1200, 1000 -> 1300, 1100 -> 1400) |
| Raw opening height | door height + 80 mm (narrow frame), + 180 mm (frame) | VERIFIED [10] |
| Minimum floor-to-floor for a 2000 / 2100 mm landing door | 2450 / 2550 mm | VERIFIED in the ISO 4190-1:1990 preview (https://cdn.standards.iteh.ai/samples/9963/7e01650705a24772a17f6948047fcca8/ISO-4190-1-1990.pdf); not a toml ref |
| 1275 kg rating with 1100 mm doors (later ISO 4190-1 editions) | — | SEARCH-ONLY; I could not open the 2010 table |
| Width of each panel (centre-opening) | about LL/2 + 20-30 mm (480 mm for 900 clear) | DERIVED from the geometry (each half must clear LL/2 and lap behind the jamb); the 20-30 mm lap is an ESTIMATE |
| Panel thickness | at least 1-1/4 in (32 mm), flush hollow metal | VERIFIED [13] (US spec) |
| Panel skin | 16 ga (0.0598 in = 1.52 mm), stiffeners at most 8 in (203 mm) apart | VERIFIED [13]; mm conversion DERIVED |
| European panel skin | 1.5 mm sheet + internal reinforcement | SEARCH-ONLY (SLYCMA GAIA landing-door sheet; the PDF returned 403) |
| Panel to frame column and panel to sill clearance | 1/4 in (6.35 mm) shims | VERIFIED [12] |
| Gaps between panels and to the frame, EN 81 | at most 6 mm, up to 10 mm with wear | SEARCH-ONLY (Elevator World article summary; page 403). An older UK code on vLex says "less than 1/4 in (6 mm)", VERIFIED there |
| Centre meeting gap seen in a photo | ~6 mm | DERIVED [2]: seam 5-6 px FWHM at 3648 px; panels 700 px across = 800-900 mm, so 1.14-1.29 mm/px |
| Visible height / width, frontal photo | 2.41 | DERIVED [1]: 1572 / 652 px at 3840 px; the halves are 322 and 330 px, so the door is centre-opening |
| Bottom guides | 2 gibs + 1 safety retainer per panel, in the sill groove with 1/8 in (3 mm) clearance | VERIFIED [12]; [13] also asks for 2 replaceable plastic gibs per panel |
| Meeting edges | sight guards on each meeting edge of centre-opening doors | VERIFIED [13] |
| Finish | hairline (SUS-HL) or painted steel sheet (Asia/EU); No.4 satin or prime coat (US) | VERIFIED [11]; US: Mitsubishi DiamondTrac brochure https://mitsubishielevator.com/uploads/files/DiamondTracStreamlineNov2024R.pdf lists "SUS #4" or "Prime coating" for door, jamb and transom, read in text, not a toml ref |
| Door strength, EN 81-20 | 300 N gives at most 1 mm permanent and 15 mm elastic deformation; 1000 N gives no significant permanent deformation | VERIFIED on a secondary wiki only (https://www.designingbuildings.co.uk/wiki/Lift_Standards%3A_EN_81-20_and_EN_81-50); not checked against the standard |

### Landing frame, head, sill

| Figure | Value | Status / source |
|---|---|---|
| Frame face, standard frame door | 120 mm jambs, 150 mm head | VERIFIED [10] |
| Narrow frame | 50 mm all round | VERIFIED [10] (the KONE MonoSpace 500 guide also lists 120 / 50 mm) |
| Frame sheet (US) | #14 USS gauge (5/64 in = 1.98 mm) | VERIFIED [13]; mm DERIVED |
| Frame depth | equal to the shaft wall thickness, including plaster | VERIFIED [13] (freight section of the same spec) |
| Jamb styles | narrow, square, splayed, each with or without a transom panel | VERIFIED [11] |
| Wide "architrave" look | a stainless jamb face ~12% of the door width (~45 of 370 px in [4]); transom panel with the indicator in [2] | ESTIMATE from photos [2] and [4]; no mm figure |
| Sill material | extruded hard aluminium standard, stainless optional | VERIFIED [11]; [13] asks for extruded aluminium, one piece |
| Sill thickness / nosing | at least 3/4 in (19 mm) / about 1 in (25 mm) deep | VERIFIED [13] |
| Sill depth, front to back | 75 mm for a 2-panel centre-opening door (Fermator Platinum), 110-120 mm for 2-panel side-opening | SEARCH-ONLY (the catalogue PDF sits behind a form) |
| Sill grooves | one groove per moving panel line; Fig. 2 shows two grooves and a nose | VERIFIED [12] (drawing, no dimensions) |
| Car sill to landing sill gap | 1-1/4 in (32 mm) | VERIFIED [12] and [8] (maximum) |

### Hall call station, lantern, indicator

| Figure | Value | Status / source |
|---|---|---|
| Hall call buttons, centre height | 42 in (1065 mm) | VERIFIED [8]. NY OGS 142861 also says 42 in (SEARCH-ONLY) |
| Button size | at least 3/4 in (19 mm); up button on top; raised or flush | VERIFIED [8] |
| Lit button colours | yellow-orange, white or blue halo; hairline stainless buttons | VERIFIED [11] |
| Call station faceplate (modern) | 91 x 171 x 19 mm, brushed stainless | VERIFIED [14] (LOP 51) |
| Direction indicator / position indicator | 91 x 101 x 19 / 260 x 91 x 19 mm | VERIFIED [14] |
| Faceplate with indicator + two buttons | aspect 1 : 5.6 | DERIVED [1] (76 x 422 px). At a 91 mm width that is ~510 mm tall, an ESTIMATE |
| Hall lantern centreline | at least 72 in (1830 mm) | VERIFIED [8] |
| Lantern visual element | at least 2-1/2 in (64 mm) | VERIFIED [8] |
| Floor numbers on both jambs | 2 in (50 mm) high, centred at 60 in (1525 mm) | VERIFIED [8] and [13] |
| Landing controls 900-1100 mm (EN 81-70) | — | not verified (see the end) |

The photos agree with these figures: the Sun Queen faceplate's buttons sit at roughly hip-to-waist height ([1]). The
BankTaiwan indicator is in the transom above the doors ([2]). The Rouses lantern arrows are on the jamb near the head ([4]).

### Ageing, broken and dead

- **Scratches and fingerprints**: smudges and wipe streaks run horizontally across the panels at hand height ([2], [4]).
  The non-directional texture of [2] hides scratches better than hairline does.
- **Kick-height wear**: [6] shows scrapes along the bottom ~150 mm of a painted panel and chips on the jamb edge (ESTIMATE
  from the photo). [4] is scuffed in the lower third. [15] gives a real impact height of about 11 in (280 mm).
- **Bent panel**: [4] shows waviness across the panel width, which reads as rippled reflections. No source gives mm.
- **Forced open** ([15], VERIFIED):
  - The door is pushed in at the bottom, the gib brackets bend and leave the sill groove, and the lower door section is bent.
  - The panel stays hung from its top track: the upthrust eccentrics and top retainers held.
  - Photo 3 shows a gib as a steel L-bracket with a green plastic shoe. Photo 5 shows the corroded bottom of the panel.
  - For a game image (ESTIMATE): one panel pushed back into its pocket and the other bowed inward at the bottom,
    swinging free of the sill, with the black shaft behind ([3]).
- **Dead / taped off**: a paper "OUT OF ORDER" sheet taped to the jamb ([4]); tape strips across the opening at roughly
  1.0-1.6 m with a notice hung on them ([5], heights an ESTIMATE from the photo); a notice taped to the panel ([6]).
- **Abandoned lobby**: open entrances read as flat black (sRGB 2,2,2 in [3]), with stone jambs and dust and debris on the floor.

### Palette

All values are sRGB, the mean (or median, where stated) of a pixel patch in a Commons thumbnail. They depend on the
camera's white balance, so treat them as estimates. Boxes are given in thumbnail pixels (x0,y0,x1,y1).

| What | sRGB | Ref, patch |
|---|---|---|
| Hairline stainless, upper panel under fluorescent light | 176,177,185 | [2] 960 px (515,330,580,420) |
| Same, mid panel | 143,147,156 | [2] (515,440,580,520) |
| Same, darker reflection low on the panel | 90,91,96 | [2] (515,540,580,630) |
| Stainless jamb return in shadow | 74,72,74 | [2] (688,250,700,600) |
| No.4 stainless, band facing a fluorescent tube | 164,173,188 | [4] (180,320,255,360); the brightest streaks are 255 |
| No.4 stainless, dark band | 79,79,77 | [4] (180,420,255,500) |
| Aluminium sill nose (worn, lit edge) | 114,114,111 | [4] 3840 px rows 2074-2078. The grimy sill top is ~55,52,47; low confidence |
| Painted frame, cream, lit | 206,203,197 | [6] (378,300,392,480) |
| Painted frame, shaded | 157,150,137 | [6] (378,650,392,900) |
| Painted door panel | 166,158,146 | [6] (450,700,600,850) |
| Painted panel, scuffed kick zone | 126,114,101 | [6] (450,950,600,1080) |
| Faceplate steel, dim light | 74,78,74 | [7] (495,400,515,700) |
| Lit button core, yellow-orange | 243,209,5 | [7] (560,960,600,990) |
| Lit button rim, orange | 212,89,0 | [7] median of (550,935,600,975) |
| Open shaft | 2,2,2 | [3] (90,200,150,500) |
| Barrier tape strip / anchor patch | 237,141,135 / 215,67,84 | [5] medians |

Mitsubishi [11] lists the lit-button colours as yellow-orange, white or blue, consistent with [7].

### Could not verify

- The **EN 81-20 text** itself (paywalled): the 6 mm / 10 mm gap limits, the strength tests and how panels must be
  guided at the bottom are all secondary.
- **ISO 4190-1:2010** (or ISO 8100-30): the 900 mm / 1275 kg rows. I read only the 1980 table and the 1990 front matter.
- **Sill depth** in mm from a maker's drawing: Fermator's 75 mm is SEARCH-ONLY, and neither [12] nor [13] gives it.
- **Panel lap behind the jamb**, and so the exact width of each panel: ESTIMATE.
- **EN 81-70 landing control height** (900-1100 mm) and button size: from memory, not found in a readable source.
- **Hall station sizes of the 1980s-90s**: only a modern product [14]. The longer combined indicator-and-button plates
  in [1] and [7] are measured only as ratios.
- **A photograph of a forced or jammed centre-opening landing door on a black shaft**: none found on Commons. [3] shows
  open shafts with the doors gone, and [15] describes and partly shows a forced door.
- **Hairline vs No.4**: [11] confirms hairline in Asia/EU and the DiamondTrac brochure confirms No.4 in the US. The
  finish in [2] looks non-directional rather than hairline.
- **Photo geometry**: [1] has deep or splayed jamb returns, so frame face widths in mm could not be taken from it.
  Only the panel ratio (panel plane) and the faceplate aspect are given.

## 5. The interior door (`interior_door`)
Companion to `interior_door.toml` (18 refs: 9 free, 9 limited; 27 measures; 13 palette samples).
Ref numbers below are the 1-based `[[ref]]` order in the TOML.

Status markers: **VERIFIED** read on the page/PDF (or seen in the image); **SEARCH-ONLY** seen only in a
search summary; **DERIVED** computed (working shown); **ESTIMATE** no source / judged from a photo.

### The references

| # | Class | What | Viewed? |
|---|---|---|---|
| 1 | free, CC BY-SA 3.0 Corn cheese | [Door_Bedroom_rotated.jpg](https://commons.wikimedia.org/wiki/File:Door_Bedroom_rotated.jpg): white six-panel moulded door, round satin knob, 3 hinges, grime by knob | yes, full original; SHA-1 matched locally |
| 2 | free, CC BY-SA 3.0 BlastOButter42 | [Gold_doorknob.jpg](https://commons.wikimedia.org/wiki/File:Gold_doorknob.jpg): polished-brass bell knob on round rose, latch faceplate, chipped/scuffed white latch edge | yes, 960 px thumb; SHA-1 from API |
| 3 | free, CC0 Tomwsulcer | [Interior door being shortened...](https://commons.wikimedia.org/wiki/File:Interior_door_being_shortened_wood_bottom_being_removed.JPG): cut bottom of a hollow-core slab, stamp "6'08 1-3/8 HC" | yes, original; SHA-1 matched |
| 4 | free, CC0 Tomwsulcer | [Chiseling a hole for the door hinge...](https://commons.wikimedia.org/wiki/File:Chiseling_a_hole_for_the_door_hinge_while_comparing_it_to_previous_door.JPG): old red-brown stained door edge on a new slab; new stile edge with the two skins as thin lines | yes, original; SHA-1 matched |
| 5 | free, CC0 Tomwsulcer | [After using a butt marker...](https://commons.wikimedia.org/wiki/File:After_using_a_butt_marker_to_chisel_out_hole_for_door_hinge.JPG): radius-corner butt hinge in its mortise; empty mortise in old stained door | yes, original; SHA-1 matched |
| 6 | free, CC0 Best Tech Nick 25 | [Hohlkammertuerblatt Roehrenplatte Querschnitt1.jpg](https://commons.wikimedia.org/wiki/File:Hohlkammert%C3%BCrblatt_R%C3%B6hrenplatte_Querschnitt1.jpg): European leaf section, rebated edge, tubular chipboard core | yes, 960 px; SHA-1 from API |
| 7 | free, CC BY 2.0 Shixart1985 | [Close-up of a door knob and keyhole.jpg](https://commons.wikimedia.org/wiki/File:Close-up_of_a_door_knob_and_keyhole.jpg): European lever on round rose + key escutcheon, white door | yes, 960 px; SHA-1 from API |
| 8 | free, CC BY-SA 3.0 Spiel | [Winchester Mystery House (door to nowhere).jpg](https://commons.wikimedia.org/wiki/File:Winchester_Mystery_House_(door_to_nowhere).jpg): white 4-panel door high in an upper wall, sign "DOOR TO NOWHERE" | yes, original; SHA-1 matched |
| 9 | free, CC BY 2.0 Paul Sableman | [Barricaded Door (8466040355).jpg](https://commons.wikimedia.org/wiki/File:Barricaded_Door_(8466040355).jpg): two weathered planks nailed across a door in a brick wall | yes, 960 px; SHA-1 from API |
| 10 | limited | [JELD-WEN Canada Moulded Door Designs Dimensional Specifications, rev 11/18/2015](https://edge.sitecorecloud.io/jeldwencanada1-jeldwen-p523-e8d9/media/Project/JeldWen/JeldWenCanada/Articles/Documents-Video/Consumer-Size-Guides/Moulded_Door_Specifications_11_2015_Revised_3.pdf) | text read; pp. 14, 17, 28, 31 rendered and viewed |
| 11 | limited | [Masonite Molded Door Facing Dimensional Specifications 2020, DD-MIC-19001 Rev B](https://pdf.lowes.com/productdocuments/82f41f1f-45a0-4077-b8eb-49cf4e91a3a2/63792860.pdf) | text read; p. 7 viewed |
| 12 | limited | [Masonite Interior Doors catalog, RES-24121 Feb 2025](https://res.cloudinary.com/hdi/image/upload/v1626462038/Suppliers/Masonite/Documents/Brochures/Masonite_Interior_Doors_Product_Catalog_Rugby.pdf) | text read; p. 29 (swatches) viewed and sampled |
| 13 | limited | [Steves & Sons lauan doors, standard dimensions, rev 1-22-24](https://millwork.bc.com/wp-content/uploads/2024/02/F-LN_TXT_80-1-22-2024.pdf) | p. 2 viewed |
| 14 | limited | [JLC Feb 2001, "Inside Interior Doors", Dave Holbrook](https://www.jlconline.com/wp-content/uploads/sites/4/2001/inside-interior-doors-tcm96-1083869.pdf) | text read |
| 15 | limited | [Schlage A Series cut sheet](https://commercial.schlage.com/content/dam/allegion-us-2/web-files/schlage/information-documents/Schlage_A_Series_Cut_Sheet_113208.pdf) | text read |
| 16 | limited | [This Old House, How to Install a Lockset](https://www.thisoldhouse.com/home-safety/how-to-install-a-lockset) | text read (fetch) |
| 17 | limited | [Alexandria Moulding catalog](https://izhgqk.files.cmp.optimizely.com/download/assets/ALEXANDRIA_MW_Catalog_RCM.pdf/2baeec08b67911f0ac71861ac88494f1) | casing page (p. 8) viewed |
| 18 | limited | [Vivid Doors, 2040x726x40 Classical 2P white moulded](https://vividdoors.co.uk/internal-doors/classical-2p-white-moulded-internal-doors/2040x726x40mm-classical-2p-white-moulded-internal-doors) | text read (fetch) |

### The leaf

**Sizes, US.** Nominal widths 12 to 36 in, all 6'8" (80 in) tall, in the maker's table [10] **VERIFIED**.
Residential passage sizes 24/28/30/32/36 x 80 in = 610/711/762/813/914 x 2032 mm **DERIVED** (x 25.4).
Slabs come 5/32 to 1/4 in under nominal with a 3-degree bevel on the stile edges [14] **VERIFIED**.
Thickness 1-3/8 in (34.9 mm): stamp "6'08 1-3/8 HC" on the cut slab in [3] **VERIFIED** (stamp is upside-down and partly
legible; "6'08 1-3/8 HC" and "LAUAN" are clear, so that slab is a flush lauan door, not a moulded one).

**Sizes, UK/Europe.** Metric 2040 x 726 x 40 mm, hollow core, ~14.0 kg, primed, max trim 8 mm per edge [18] **VERIFIED**.
Note: metric UK leaves are **40 mm**, not 35 mm. UK imperial is 1981 x 762 x 35 mm ("most typical internal door sizing in
England & Wales"; also 610/686/838 x 1981 x 35) on [Latham's guide](https://lathamssteeldoors.co.uk/blog/home-security/a-guide-to-uk-standard-door-sizes) **VERIFIED** (not a TOML ref).
526-926 mm metric width range: **SEARCH-ONLY**.

**Facing blank.** The moulded skin is made oversize: 80.75 in tall for a 6'8" door (80.71 on some JW designs), width =
nominal + 3/8 in, +/- 1/16 in [10][11] **VERIFIED**; trimmed after pressing.

**Six-panel (JELD-WEN "Colonist", Masonite "Six Panel Smooth").** [10] p. 31, drawing viewed, **VERIFIED**:
- heights, top to bottom: top rail 4.51 / top (small) panels 8.54 / rail 3.71 / upper long panels 24.23 / lock rail 6.78 /
  lower long panels 24.23 / bottom rail 8.76 in (sum 80.76 = 80.75 blank).
- widths at 32 in: outer stiles 4.345, panels 9.956, centre stile 3.775 in (2 x 4.345 + 2 x 9.956 + 3.775 = 32.377, checks).
  Panel width varies by door width, stile and centre stile stay put (24: 5.956; 28: 7.956; 30: 8.956; 36: 11.956; 26 and
  34 use 5.345 in stiles).
- sticking (the moulded bevel framing each panel): 1.87 in wide x 0.43 in deep, "Patented INP sticking".
- Masonite's six-panel table [11] p. 15 (text only, drawing not viewed) gives 4.34 / 9.96 / 3.78 at 32 in: the same facing.

**Two-panel.** Square top, Masonite "Two Panel Smooth" [11] p. 7, viewed, **VERIFIED**: 4.51 / 36.48 / 6.78 / 24.23 / 8.76 in;
32 in: stiles 5.34, panel 21.69; INP profile 1.87 wide x 0.55 deep with a 0.12 in flat step (Masonite draws it deeper than
JELD-WEN's 0.43; both **VERIFIED**, the difference is real or drafting, not resolved).
Arch top ("colonist"-era Princeton/Cambridge style), JW Princeton [10] p. 14 **VERIFIED**: 5.51 (top rail at the arch crown) /
43.19 / 3.69 / 19.69 / 8.63 in; 32 in: stiles 4.743, panel 22.876; cove-and-bead sticking 1.82 x 0.43.
JW Camden, the same arch-top two-panel in **textured oak woodgrain** [10] p. 17 **VERIFIED**: 4.96 / 43.11 / 3.74 / 19.75 / 9.15;
32 in: stiles 4.775, panel 22.812 (not in the TOML).
"Craftsman" style: JW pages 19-20 list "Craftsman III" (heights 4.80 / 16.00 / 4.50 / 45.94 / 9.47 from text only, drawing
not viewed, so not used).

**Lock rail lands at knob height.** Six-panel and square two-panel: 8.76 + 24.23 + 6.78/2 = 36.38 in from the facing bottom
**DERIVED**, i.e. the 36 in knob bore [16] sits in the middle of the lock rail. On the six-panel the 2-1/8 in bore at 2-3/8 in
backset reaches 2.375 + 1.0625 = 3.44 in from the edge, inside the 4.345 in stile **DERIVED**.

**Hollow-core build.**
- [14] **VERIFIED** (2001): molded hardboard skins laminated to a perimeter frame; hollow core = "a cardboard honeycomb grid
  separates and stiffens the thin wood veneer or hardboard skins. Solid wood, particleboard, or polystyrene lock blocks provide
  rigidity at the lockset location"; hollow-core doors often have wider rails and stiles than solid-core ones; laid up by hand
  ("loose layup"), cold-pressed in stacks of 30-60, then trimmed. Trim limits: rails no less than 1-1/4 in after cutting; lock
  stile >= 13/16 in, hinge stile >= 1 in. A 2'6" x 6'6" hollow slab cost about $31 in 2001.
- [13] drawing **VERIFIED**: paper core (drawn as a diamond grid), "PB Lock Block 3" x 30"" notched into the lock-side stile at
  mid-height, stiles and rails 1-1/8 x 1-1/8 in. Skins therefore (1.375 - 1.125)/2 = 1/8 in = 3.2 mm each **DERIVED**
  (1/8 in hardboard skins are also in a supply listing, **SEARCH-ONLY**).
- [3][4] photos **VERIFIED by viewing**: the cut bottom shows a thin skin and a separate solid bottom-rail strip glued in; the
  stile edge shows softwood between two thin skin lines.
- Europe [6] **VERIFIED by viewing**: tubular chipboard ("Roehrenspan") core and a rebated edge that laps the frame stop
  (the European "gefaelzt" leaf); no dimensions on the file page.
- Masonite stile rule: [12] says outer stile >= 3-7/16 in for a 2-1/8 in bore at 2-3/8 in backset **VERIFIED**; Masonite's
  [Heritage design/size sheet](https://pdf.lowes.com/productdocuments/5a59816f-4225-4892-97d5-89601adc6247/48338036.pdf) says
  >= 3.6875 in (2-3/8 backset) and >= 4.0625 in (2-3/4 backset) **VERIFIED**. 3-7/16 = backset + bore radius with no margin;
  3.6875 keeps 1/4 in of wood. Both Masonite; the newer catalog is the looser figure.

**Bore and hinges.** Face bore 2-1/8 in (hole saw), edge bore 7/8 in spade bit, backset 2-3/8 in interior / 2-3/4 in exterior,
knob 36 or 38 in above the floor [16] **VERIFIED**. Schlage's F-series prep sheet
[RF103](https://www.schlage.com/content/dam/sch-us/documents/pdf/installation-manuals/RF103.pdf) agrees: 2-1/8 in (54 mm)
hole, 7/8 in (22 mm) edge hole, latch faceplate 1 in (25 mm) wide, mortise 2-1/4 in (57 mm), door 1-3/8 to 1-3/4 in
(35-44 mm), backsets 60/70/127 mm **VERIFIED** (not a TOML ref). Kwikset retail listings give a 1 in edge bore **SEARCH-ONLY**.
Hinges: 3 on the six-panel door in [1] **VERIFIED by viewing**. Leaf length ~3.5 in **ESTIMATE**: in [5] the hinge spans ~450 px
along the edge; scaled by the 1-3/8 in edge (~175 px) that is 3.5 in, by the leaf width it is nearer 4 in. 3-1/2 x 3-1/2 in
residential butts with radius corners: **SEARCH-ONLY** (radius corners **VERIFIED by viewing** [5]).
Hinge positions 7 in from the top and 11 in from the bottom, middle centred: WoodWeb forum posts
([page](https://woodweb.com/knowledge_base/Hinge_Placement_Rules_and_Traditions.html)) **VERIFIED** as forum opinion only (others
say 6/10 or 5/10); not a TOML measure.

### Jamb and casing

- Jamb width 4-9/16 in (116 mm) for a 2x4 stud wall with 1/2 in drywall each side; 6-9/16 in for 2x6; flat, single- or
  double-rabbet jambs [12] p. 35 **VERIFIED**; the wall build is also stated by [doornmore](https://doornmore.com/help/jamb-width.html)
  **VERIFIED** (3-1/2 + 2 x 1/2 = 4-1/2 in wall, +1/16 in **DERIVED**). Jamb stock thickness (commonly 11/16 in): **not verified**.
- Casing [17] p. 8 viewed **VERIFIED**: WM356 (stepped colonial ogee) 11/16 x 2-1/4 in in pine and finger-jointed pine,
  9/16 x 2-1/4 in in primed MDF; WM366 (colonial, more steps) 11/16 x 2-1/4 (MDF 5/8); WM327 (curved clamshell-type) 11/16 x 2-1/4
  (MDF 5/8); WM316 (sloped ranch-type) 11/16 x 2-1/4; 2-1/2 in casings L492A 1/2 x 2-1/2, 87362 9/16 x 2-1/2. The catalog
  prints only codes and sizes; the style names colonial/clamshell/ranch are my reading of the profile drawings **ESTIMATE**.
- Reveal (casing set back from the jamb's inner face, commonly 3/16-1/4 in): **not verified**, ESTIMATE.
- Europe: MDF torus/ogee architrave 18 x 69 mm (and 15 x 68 mm) in UK merchant listings **SEARCH-ONLY**; nominal vs finished
  sizes differ by 5-6 mm per one retailer **SEARCH-ONLY**.

### Hardware

- Round knob: Schlage Plymouth knob 2-1/8 in (54 mm) wide, 2-5/16 in (59 mm) projection; standard rose 2-9/16 in (65 mm);
  door thickness 1-3/8 to 1-7/8 in; backset 2-3/8 in standard [15] **VERIFIED** (A Series is Schlage's Grade 2 line; the
  residential F-series Plymouth is listed at 2-3/16 in knob diameter by retailers **SEARCH-ONLY**).
- Kwikset Tylo (the bell knob in [2]): [kwikset.com](https://www.kwikset.com/products/detail/tylo-knob-hall-closet) gives door
  thickness 1-3/8 to 1-3/4 in, adjustable backset 2-3/8 to 2-3/4 in, "assembled" 2-5/8 x 2-5/8 x 2-5/16 in (probably rose dia.
  x rose dia. x projection, unlabelled), finishes Satin Nickel, Polished Chrome, Polished Brass, Satin Chrome, Antique Brass
  **VERIFIED** (not a TOML ref).
- European lever on a round rose with a separate key rose below [7] **VERIFIED by viewing**; dimensions not researched.
- Finishes: polished brass (80s-90s), antique brass, satin nickel (2000s): finish names **VERIFIED** on the Kwikset page;
  which decade used which is **ESTIMATE**.

### Paint and ageing

- Moulded slabs ship primed white, textured (embossed woodgrain) or smooth: retailer listings **SEARCH-ONLY**; [12] prints a
  "PRIMED" swatch (sampled) **VERIFIED**. [14]: hardboard facings also come embossed to imitate stained wood; makers warn against
  water-based primers on veneer; all six faces should be sealed but top/bottom edges are often left bare **VERIFIED**.
- Yellowing: drying-oil (and to a lesser degree alkyd) white films yellow in the dark by "thermally induced oxidative
  reactions" and bleach back in daylight; acrylic films did not yellow (Levison, [JAIC 1985 24(2)](https://cool.culturalheritage.org/jaic/articles/jaic24-02-002.html))
  **VERIFIED** (not a TOML ref). So a 1970s-90s oil/alkyd gloss door yellows most where it is shaded (behind a door, in a
  closet); heat and kitchen fumes worsen it **SEARCH-ONLY** (retailer page, 403 on fetch).
- Wear seen in photos **VERIFIED by viewing**: grime as a dark vertical smear on the latch stile beside the knob [1]; scuffs and
  chips along the latch edge and around the faceplate [2]; stained door with worn, lighter edges [4][5]. A hole punched through
  a hollow-core door: only the caption of [4] ("had a hole punched in it"); no free photo of the hole found. Split skins: no
  photo found.

### Palette (sRGB, mean of a pixel box; sampler converts via `sips` to BMP and averages encoded values)

| What | sRGB | Ref | Basis |
|---|---|---|---|
| white paint, lived-in | 222,222,229 | 2 | photo; slightly cool camera WB |
| primer swatch | 228,227,225 | 12 | maker's printed swatch, PDF rendered by `sips` |
| white, yellowed | 232,230,219 | 1 | photo, raw 128,127,121 x 1.8125 (232/128) to undo underexposure; the hue is the datum, the level is DERIVED |
| grime by knob | 205,205,190 | 1 | raw 113,113,105 x 1.8125 |
| casing paint | 237,236,227 | 1 | raw 131,130,125 x 1.8125 |
| brown stain, dark | 73,33,22 | 5 | photo of stained door edge |
| brown stain, lighter | 87,41,35 | 4 | photo |
| lauan skin, bare | 178,163,160 | 4 | photo (a drill-photo box gave 172,158,159) |
| polished brass knob | 125,105,70 | 2 | photo; mean incl. reflections, highlights run to near white |
| satin nickel hinge | 130,130,126 | 5 | photo; finish not stated (a darker box gave 105,105,99) |
| satin/chrome knob | 152,158,156 | 1 | raw 84,87,86 x 1.8125 |
| brushed nickel lever | 133,122,116 | 7 | photo; warm room reflections |
| weathered board | 95,87,80 | 9 | photo |

All palette values are **ESTIMATE from photos** except the primer swatch (a maker's print, still an estimate of the real paint).
No brown **textured woodgrain moulded face** was found in a free photo; the brown values come from a stained door edge.
No antique-brass sample.

### Places

- Door to nowhere, high in a wall: [8] Winchester House **VERIFIED by viewing**. Also seen, not used: a red "EMERGENCY ONLY" door
  high in a demolished mill wall, Galashiels ([geograph 1375072](https://commons.wikimedia.org/wiki/File:A_door_to_nowhere_-_geograph.org.uk_-_1375072.jpg),
  CC BY-SA 2.0 Walter Baxter, sha1 e7f30606ba053d6ef325b3f23ee4bc04c672c165, viewed); a dormer door over a roof drop at Alcatraz
  ([Door_to_Nowhere.JPG](https://commons.wikimedia.org/wiki/File:Door_to_Nowhere.JPG), PD, sha1 f2abb10524c5c23205b37cb0caaa6cca5740e632, viewed).
- Boarded/barricaded door: [9] **VERIFIED by viewing**; boards ~11 in tall (a 2x12 is 11-1/4 in **SEARCH-ONLY** lumber convention),
  ~40 in long, two of them at roughly 1/3 and 1/2 height: **ESTIMATE**, scaled assuming a 36 in leaf (390 px wide).
- House corridor with these doors: no free photo found of a 1970s-2000s residential hall lined with moulded doors.
- Excluded on purpose: Commons "EFTA00002867 ... White six-panel door with black doorknob" (public-domain FBI evidence photo,
  Epstein files) - a clean six-panel reference, but its provenance makes it a poor asset source.

### Could not verify

- Hinge size (3-1/2 x 3-1/2 in) and hinge positions on residential prehung doors from a maker's sheet; only forum posts and a
  photo-scaled estimate.
- Casing reveal, jamb stock thickness (11/16 in), and the casing style names for each WM number.
- UK/European architrave sizes (SEARCH-ONLY), German DIN 18101 leaf sizes (not researched), European lever dimensions.
- A dated source for which knob finishes were common in which decade.
- Moulded panel recess depth beyond the sticking depth (0.43 vs 0.55 in between the two makers is unresolved).
- Free photos of: a hole punched through a hollow-core skin, a split skin, a door taken off its hinges and nailed across an
  opening (the barricade in [9] is planks across a hung door), an interior door opening onto a bricked-up wall.
- The Commons API was rate-limited during the work; four SHA-1s (refs 2, 6, 7, 9) were taken from the API but not re-hashed
  locally because only thumbnails could be downloaded.

## 6. The blast door (`blast_door`)

Subject: the hinged personnel blast door of the mid-century underground plant (1950s–1970s): a thick steel leaf, usually a welded steel shell filled with concrete, hung on heavy hinges against a steel frame cast into a concrete wall, held shut by pins, lugs or levers along its edge. Sources: the Titan II blast lock (Titan Missile Museum, complex 571-7), the Minuteman launch control centre door (Delta-01, November-1), the Diefenbunker (Carp, Ontario), Swiss shelter armoured doors (Panzertüren PT), Soviet-pattern protective-hermetic doors (ДУ / ДЗГ), and Czech, Estonian and Swiss shelters as they are now. Researched November 2026, from the web only.

Status markers:
- **VERIFIED**: read on the page or document named, or legible in the photograph named.
- **SEARCH-ONLY**: seen only in a search engine's summary; the page itself was not read.
- **DERIVED**: computed from verified figures; the working is shown.
- **ESTIMATE**: measured from a photograph; the method is shown. Treat as ±20 % at best.

The developer's spec was a steel slab about 1.2 × 2.1 m and about 30 cm thick, on heavy hinges in a deep concrete frame, with locking lugs along its edge. The size holds up. The material does not: the real doors are concrete-filled steel shells, not solid steel (see *Measurements*, rows 12 and 33).

### References

Free (may be sampled):

1. Titan II blast door face, Titan Missile Museum: pale green leaf, dark steel rim, stencilled sign. CC BY 2.0, Sam Howzit. Viewed.
2. The same Titan II door face with visitors beside it: green leaf, welded seams, dark steel rim. CC BY 2.0, TenSafeFrogs. Viewed.
3. A Titan II blast door standing open at the entrance to the cableway, the leaf swung back. CC BY 2.0, Jeff Keyzer. Viewed.
4. Titan II push-button station: "OPEN BLAST DOOR 6", and lamps to test doors 6 and 9. CC BY-SA 2.0, Los Paseos from Earth. Viewed.
5. HAER SD-50-A-54: the Delta-01 launch control centre door's edge, six lock pins extended. Public domain (HAER), Robert Lyon. Viewed.
6. HAER SD-50-A-56: the same door's inner face: the hydraulic hand pump, latch lever and ratchet, the operating plate, and the bare frame. Public domain (HAER), Robert Lyon. Viewed.
7. HAER SD-50-A-87: the same door shut, seen from the vestibule, with its hinge post and the break-in kit. Public domain (HAER), Robert Lyon. Viewed.
8. Delta-01 blast door open in the vestibule, in colour: grey leaf, six pins, hinge post, ribbed frame, door stop. Public domain, NPS photo (2012). Viewed.
9. Delta-01 door open, with the frame jamb behind it (red-capped pin sockets) and the inner capsule door. CC BY-SA 4.0, Chris Light. Viewed.
10. A Minuteman launch control centre's lock pins beside a hand, for scale. Public domain, Craftsman2001. Viewed.
11. Diefenbunker blast door open: the edge with six round sockets, two bolted hinge blocks, worn blue-grey paint, a rusted steel block on the floor. CC BY-SA 2.0, Dennis G. Jarvis. Viewed.
12. Diefenbunker main entrance: a pair of blast (freight) doors with grab handles, a crank lever and a hazard stripe. CC BY-SA 2.0, Dennis G. Jarvis. Viewed.
13. Swiss civil-defence armoured door standing open: cream leaf, black seal, two closure levers, a yellow self-rescue spanner, two hinges, a wood block under its corner. CC BY 2.0, Kecko. Viewed.
14. Zürich shelter door, close-up of its closure lever: oxblood lever and frame, white leaf, black rubber seal, the inspection card. CC BY-SA 4.0, JoachimKohler-HB. Viewed.
15. Soviet-era shelter at Kose, Estonia, abandoned: a pale blue-grey leaf flecked with rust, open in a deep concrete reveal. CC BY-SA 3.0, Ivo Kruusamägi. Viewed.
16. Parukářka shelter, Prague: a grey steel shelter door with two round hinge bosses and a small handle, open in a painted concrete reveal with a raised sill. CC BY-SA 3.0, Honza Groh (Jagro). Viewed.
17. NPS National Historic Landmark nomination, Titan II ICBM Missile Site 8 (571-7): the blast doors' weight, construction, rating and layout. Public domain (US government). Read.
18. NPS audio-described video of Delta-01: the transcript gives the door's size, thickness, paint, door stop and toolbox. Public domain (US government). Read.
19. HAER CO-84 (Launch Control Facility November-1), the text as reproduced on cryptome.org: an eight-ton door of welded steel shells filled with concrete grout. Public domain (HAER text). Read.
20. UFGS 08 39 54, *Blast Resistant Doors* (a current US federal guide specification): hinges, seating, latching. Public domain (US government). Read.

Limited (looked at and measured, never sampled):

21. Titan Missile Museum, tour stop 1 (Access Portal): "two sets of 3-ton steel blast doors", 3-ft walls. All rights reserved. Read.
22. nonplused.org panorama of the Titan II blast lock entry: the interlock, and lock pins "at left and right on the door frame". All rights reserved. The page text was read; the panorama was not viewed.
23. Kanton Schwyz, the table of Swiss shelter closures: clear sizes and leaf thickness of PT1–PT4, levers, threshold. All rights reserved. Read.
24. BABS TPH-19 (Swiss federal technical specification for shelter closures, 2023 edition): normed sizes, closure levers, seal, gap, threshold, concrete fill, RAL 1021. Reuse terms not stated. Read.
25. ОМЧС-Резерв catalogue page, Soviet-pattern protective-hermetic doors ДУ-I-7 and ДУ-I-8: opening, overall size, thickness, mass. All rights reserved. Read; its product image (a ДУ-I-1 with a red hand wheel) viewed.
26. loveproperty.com gallery of the Diefenbunker: the doors are 14 in thick and weigh two tonnes. All rights reserved. Read.
27. Dave's Cold War Canada, the 1999 Diefenbunker guides' aide-memoire: the 378-ft blast tunnel, a 12-in freight door, the main doors on an air-lock system. All rights reserved. Read.

### Measurements

| # | What | Value | Status | Ref |
|---|---|---|---|---|
| 1 | Titan II blast door, weight | 6,000 lb (2,722 kg); "3-ton" in the museum's words | VERIFIED | 17, 21 |
| 2 | Titan II blast door, construction | "made of concrete and steel" | VERIFIED | 17 |
| 3 | Titan II blast door, rating | "well over 300 pounds per square inch" (> 2.07 MPa, > 20 bar) | VERIFIED | 17 |
| 4 | Titan II blast lock | Door 6 is "one of four identical doors"; doors 6 and 7 interlocked, enclosing a room about 10 ft (3.0 m) long | VERIFIED | 17 |
| 5 | Titan II blast lock, depth | Door 6 is 55 steps and 35 ft (10.7 m) below the top of the access portal | VERIFIED | 17 |
| 6 | Titan II blast lock walls | 3 ft (1 m) of concrete and steel (museum); "about 4 feet (1.2 m)" (nonplused). The two disagree | VERIFIED | 21, 22 |
| 7 | Titan II leaf width, height, thickness | not found | — | — |
| 8 | Titan II leaf size implied by its weight | at 2.4 t/m³ (row 12): 2,722 / 2,400 = 1.13 m³, i.e. 3.8 m² of face at 0.30 m thick, or 1.2 × 2.06 m at 0.46 m thick. The doors are bigger, thicker or denser than the spec | DERIVED | 17 |
| 9 | Minuteman LCC (Delta-01) door, leaf | 5½ × 6½ ft (1.68 × 1.98 m) | VERIFIED | 18 |
| 10 | Minuteman LCC door, thickness | 3 ft (0.91 m) | VERIFIED | 18 |
| 11 | Minuteman LCC door, weight and build | eight tons; "welded steel shells filled with concrete grout" | VERIFIED | 19 |
| 12 | Minuteman LCC door, mean density | 1.68 × 1.98 × 0.91 = 3.04 m³; 8 short tons = 7,257 kg; 7,257 / 3.04 = 2.39 t/m³ (a concrete-filled shell; solid steel is 7.85) | DERIVED | 18, 19 |
| 13 | Minuteman LCC door, lock pins | 6, all on the free (latch) edge, none on the hinge edge (counted in refs 5, 8, 9) | ESTIMATE | 5 |
| 14 | Minuteman pin positions | from the top, as a fraction of leaf height: about 0.06, 0.33, 0.44, 0.555, 0.665, 0.92. One pin near each corner, four bunched in the middle about 0.22 m apart. Refs 5 and 8 agree within 0.03 | ESTIMATE | 8 |
| 15 | Minuteman pin end, diameter | about 75–90 mm (3–3½ in). On ref 8 the leaf edge spans 755 px for 1.98 m (2.6 mm/px) and a pin face is 28–30 px wide, so 73–79 mm. Ref 10, against an adult hand, gives about 60–90 mm | ESTIMATE | 8 |
| 16 | Minuteman pin, throw when extended | about 0.8–1.0 pin diameters (75–100 mm), compared with the pin's own width on ref 5 | ESTIMATE | 5 |
| 17 | Minuteman door, effort to seat it | "Approximately 40 lbs" (178 N) on the ratchet handle "to fully seat the door" (legible on the operating plate) | VERIFIED | 6 |
| 18 | Minuteman door, break-in toolbox | red, on wheels, 3 ft × 18 in (0.91 × 0.46 m), "tools to open the door manually" | VERIFIED | 18 |
| 19 | Minuteman door stop | a solid steel yellow stopper with a black rubber bumper, standing out from the vestibule wall | VERIFIED | 18 |
| 20 | Diefenbunker blast doors, thickness and weight | 14 in (356 mm), two tonnes. Other figures, 1.8 t (Legion Magazine) and about 15 in (ConstructConnect), were seen only in search summaries | VERIFIED (14 in, 2 t) | 26 |
| 21 | Diefenbunker leaf face implied | 2,000 / (2,400 × 0.356) = 2.34 m², about 1.1 × 2.1 m: the developer's spec | DERIVED | 26 |
| 22 | Diefenbunker freight door, thickness | 12 in (305 mm) | VERIFIED | 27 |
| 23 | Diefenbunker leaf edge | 6 round sockets of about 50–60 mm in a row on the edge face (about 45 px each where the leaf is about 1,750 px tall for an assumed 2.1 m) | ESTIMATE | 11 |
| 24 | Diefenbunker hinges | 2, each a pin barrel between bolted blocks (4 bolts at the wall), standing about 0.25–0.30 m off the wall face. A large box sits between them on the hinge side, unidentified | ESTIMATE | 11 |
| 25 | Swiss Panzertür PT1, clear opening and leaf | 800 × 1,850 mm clear; leaf 200 mm thick; 3 bar | VERIFIED | 23, 24 |
| 26 | Swiss PT2 / PT3 / PT4 | 1,000 × 1,850 / 1,400 × 2,200 (special) / 600 × 1,200 mm, all with a 200 mm leaf | VERIFIED | 24 |
| 27 | Swiss PT, gap between frame and leaf | 5–7 mm, so that no torchlight shows through | VERIFIED | 24 |
| 28 | Swiss PT, leaf fill | filled completely with C25/30 concrete (Dmax 16 mm); cast closed, into the wall's formwork, together with its frame | VERIFIED | 24 |
| 29 | Swiss PT, clearance to floor and ceiling | the door body at least 4 cm from the finished floor and from the ceiling | VERIFIED | 24 |
| 30 | Swiss PT1, weight | about 0.9–1.0 t, assuming a leaf of about 0.96 × 2.01 × 0.20 m (an assumed 80 mm lap) = 0.39 m³ at 2.4–2.6 t/m³ | ESTIMATE | 24 |
| 31 | Soviet-pattern ДУ-I-7 | opening 800 × 1,800 mm; overall with hinges 1,266 × 2,136 × 390 mm; leaf width 1,136 mm; 620 kg. The page contradicts itself on width, and hkz.ru gives 745 kg | VERIFIED | 25 |
| 32 | ДУ-I-7, lap and hinge stand-off | the leaf laps the opening by (1,136 − 800)/2 = 168 mm at the sides and (2,136 − 1,800)/2 = 168 mm top and bottom; the hinges stand 1,266 − 1,136 = 130 mm beyond the leaf | DERIVED | 25 |
| 33 | The developer's spec, weight | 1.2 × 2.1 × 0.30 = 0.756 m³: about 1.8 t as a concrete-filled shell (2.39 t/m³, row 12), 5.9 t as solid steel (7.85 t/m³) | DERIVED | 18, 19 |
| 34 | Clear opening behind a 1.2 × 2.1 m leaf | about 0.85–1.0 × 1.80–1.90 m: a lap of 100–170 mm per side (rows 25, 32). The leaf closes against the frame's face, so the opening is smaller than the leaf | DERIVED | 24, 25 |
| 35 | Minuteman LCC depth | the LCC at Delta-01 is 31 ft (9.4 m) below the facility (nps.gov/places/delta-01.htm) | VERIFIED | — |
| 36 | Swiss closure levers | at least two per closure; play between inner and outer lever at most 2.5 cm at the lever's rim; the lever's piston seats 0.5–2.5 mm from its support | VERIFIED | 23, 24 |

### Mechanism

**Hinges.** "Blast door hinges are normally full surface" (ref 20, VERIFIED). The doors show two kinds, both surface-mounted and both standing off the wall:
- *Hinge post* (Minuteman LCC, refs 7, 8): a vertical shaft beside the opening, carried in round bolted bearing housings at the top and bottom, with two heavy box-section arms reaching to the leaf (ESTIMATE).
- *Barrel hinges on bolted blocks* (Diefenbunker, ref 11; Swiss, ref 13; Prague, ref 16): two hinges, each a vertical pin barrel between a block bolted to the wall and a strap or block on the leaf. On the Swiss PT the hinge bolts and straps are welded to the frame before casting (ref 24, VERIFIED).

In every photo the hinges stand well off the face, so that the thick leaf can swing back against the wall: 130 mm on the ДУ-I-7 (DERIVED) and about 0.25–0.30 m at the Diefenbunker (ESTIMATE).

**Lugs, pins and levers (none of them a hand wheel):**
- *Minuteman LCC: hydraulic lock pins with a hand pump* (refs 5, 6, 8, 9).
  - Six steel pins on the free edge are pushed into red-capped sockets in the frame jamb (ref 9).
  - They are driven by a reciprocating hand pump on the inner face: two long pump levers above a pump block, with a plate reading "PUMP GROUP, RECIPROCATING HAND DRIVEN" (ref 6, legible).
  - Before the pins go in, a latch lever with a ratchet handle pulls the door fully shut ("approximately 40 lbs … to fully seat the door"). The latch, latch lever and ratchet handle must hang "vertically down" before the door is swung (ref 6, VERIFIED).
  - The seating faces are left bare: "DO NOT PAINT IN THIS AREA" (ref 6).
- *Titan II: electro-hydraulic pins with a push button* (refs 4, 17, 22).
  - The door opens by a push button ("OPEN BLAST DOOR 6"), with lamps to test doors 6 and 9 (ref 4).
  - The lock pins are "at left and right on the door frame" (ref 22, VERIFIED): in the frame, on both jambs.
  - Without power at Damascus in 1980, the crew "hooked up a manual, hydraulic pump to the locking pin cylinder" of Door 6 (Wikipedia, VERIFIED). A tour script says they had to "hand pump through blast doors" (arkansasheritage.com, VERIFIED).
  - Doors 6 and 7 are interlocked (refs 17, 22).
- *Swiss PT: closure levers* (refs 13, 14, 23, 24).
  - At least two levers per door (ref 23, VERIFIED). Each turns a shaft (Verschlusswelle) with an inner and an outer lever, and swings a piston against a support on the frame (ref 24, VERIFIED).
  - In refs 13 and 14 each lever is a short round bar on a square boss with a hex nut, one high and one low near the free edge.
  - A lock pin stops a lever from turning by itself. The standard doors have no locks (ref 24, VERIFIED).
- *Crank lever dogs* (ref 12, Diefenbunker): a crank lever on a spindle boss under a grab handle, with a row of square lugs or keepers along the jamb (ESTIMATE). The York Cold War Bunker door (geograph 5267046, viewed, not listed) carries short lever handles along its free edge.
- *Hand wheels exist and are avoided.* They appear on:
  - the November-1 vestibule door (HAER CO-84-19), which has two wheels;
  - the Minot outer door ("DO NOT SPIN WHEEL! Turn wheel approximately 9 turns", USAF photo);
  - the Greenbrier's doors;
  - the Soviet ДУ series: two wheels driving a bevel gearbox and screw rods with wedges (ref 25, hkz.ru);
  - the door at Kose (ref 15).

**Seal and threshold.**
- Seal:
  - Swiss PT: a rubber seal glued into a groove in the frame, its ends butted on the hinge side, never painted over (ref 24, VERIFIED).
  - Soviet ДУ: a porous-rubber seal round the leaf's edge (hkz.ru, VERIFIED).
  - Minuteman: bare metal seating faces (ref 6).
- Threshold:
  - Swiss PT: a removable steel L-profile bolted to the frame, or a fixed concrete sill (refs 23, 24, VERIFIED).
  - Prague: a raised step (ref 16).
  - Delta-01: the frame runs down to the floor (refs 8, 9, ESTIMATE).

**Which way it swings.** A blast door is meant to seat toward its frame under the blast. UFGS takes the overpressure direction "that causes the door to seat toward the frame" as its default (ref 20, VERIFIED). A process-industry spec (PIP ARS08390, SEARCH-ONLY) says doors "open to the outside and shall seat against the frame".

So the leaf hangs on the blast side and swings out toward the danger. Delta-01's door had to be "opened from within" (nps.gov, VERIFIED); it hangs on the vestibule side and swings into the vestibule (refs 7, 8, 9, ESTIMATE). The Swiss load case is "1 bar … von aussen, senkrecht auf die Panzertüre" (ref 24, VERIFIED).

**Held open.**
- Delta-01 has a yellow steel stop with a black rubber bumper on the vestibule wall (ref 18, VERIFIED).
- Open leaves rest on a block under the free corner:
  - a wood shim at Delta-01 (ref 8), and a block in HAER SD-50-A-55;
  - a rusted steel block at the Diefenbunker (ref 11);
  - a wood block under the Swiss door (ref 13).

**The leaf itself.**
- Minuteman: bevelled corners at the free edge, top and bottom (refs 5, 8, ESTIMATE).
- Titan II: horizontal weld seams across a painted field framed by a bare dark-steel rim (refs 1, 2).
- Swiss: a steel tray filled with concrete, its trowelled surface showing through the paint (ref 13).

### Palette

Named colours:
- The Delta-01 door "is painted grey" (ref 18, VERIFIED).
- Swiss self-rescue parts are RAL 1021, rapeseed yellow (ref 24, VERIFIED).
- No source names the Titan II door's colour. The photos show a pale green field and a dark bare-steel rim.

Sampled colours, the mean sRGB of a region of the 1,280-px thumbnail:

| What | sRGB | Light | Ref |
|---|---|---|---|
| Titan II leaf, pale green | 158, 155, 133 | warm museum tungsten | 1 |
| Titan II leaf, pale green | 155, 171, 136 | flash, nearly neutral | 2 |
| Titan II leaf, pale green, door open by the cableway | 178, 196, 157 | cool fluorescent | 3 |
| Titan II leaf rim, dark bare steel, in shade | 87, 80, 65 | warm tungsten | 1 |
| Titan II top rim, brushed steel catching light | 130, 129, 112 | flash | 2 |
| Delta-01 leaf edge, light grey | 198, 192, 190 | bright, even | 8 |
| Delta-01 hinge post, grey | 145, 142, 142 | bright, even | 8 |
| Delta-01 frame jamb, grey | 137, 133, 134 | bright, even | 8 |
| Delta-01 pin end, machined steel (24 × 26 px sample) | 148, 131, 123 | bright, even | 8 |
| Delta-01 pin sockets in the frame, red caps | 135, 80, 76 | on-camera flash | 9 |
| Diefenbunker leaf, worn blue-grey | 141, 131, 132 | warm tungsten | 11 |
| Diefenbunker hinge block, dark | 73, 68, 72 | warm tungsten, shade | 11 |
| Diefenbunker rust inside an edge socket | 193, 140, 90 | warm tungsten | 11 |
| Diefenbunker rusted steel block on the floor | 161, 116, 62 | warm tungsten | 11 |
| Diefenbunker leaf, grey (the pair) | 179, 156, 122 | strongly warm tungsten | 12 |
| Diefenbunker hazard stripe, yellow | 199, 179, 56 | warm tungsten | 12 |
| Swiss PT leaf, cream | 173, 164, 155 | even, slightly warm | 13 |
| Swiss PT rubber seal, black | 43, 43, 42 | even | 13 |
| Swiss self-rescue spanner (RAL 1021 as photographed) | 173, 139, 8 | even | 13 |
| Zürich PT leaf, white | 207, 208, 208 | flash | 14 |
| Zürich frame band, oxblood | 67, 38, 34 | flash | 14 |
| Zürich closure lever, oxblood | 86, 59, 52 | flash | 14 |
| Kose leaf, pale blue-grey flecked with rust | 147, 155, 166 | mixed bulb and flash | 15 |

Wear:
- Chipped paint shows orange-brown rust at the edges, the sockets and the floor block (ref 11).
- The abandoned Soviet leaf is freckled all over with rust (ref 15).
- Pins and seating bands are bare, bright steel (refs 5, 6, 8).

### Where they are found

- **In pairs at the foot of the entry stair (a blast lock).** At the Titan II, Door 6 is 55 steps (35 ft) down the access portal. Doors 6 and 7 are interlocked and enclose a room about 10 ft long. From the inner lock, Door 8 leads to the control centre and Door 9 to the cableway, 205 ft long and 9.5 ft across (ref 17, VERIFIED). So a door stands between a stair and a lock, between a lock and a hall, and between a hall and a long tunnel.
- **Between a tunnel junction and a capsule.** At a Minuteman LCC a lift goes down (31 ft at Delta-01) to a tunnel junction (the vestibule), and the blast door opens off it into the capsule (refs 7, 8, 18, 19). At November-1, "the tunnel junction leads through a second blast door to a 50-foot access shaft" (ref 19, VERIFIED).
- **Off a right-angle turn in a blast tunnel.** The Diefenbunker's tunnel is 378 ft long and open-ended, with a right-angled turn to the blast doors. The layout "reduced overpressure on doors by allowing blast to pass freely through". The main doors work as an air lock; the freight door is 12 in thick (ref 27, VERIFIED; ref 26).
- **At a shelter's airlock (Schleuse).** A Swiss shelter's armoured door is at the shelter wall, with an airlock and a decontamination room beyond. Ref 13's caption reads "Passage from the sluice chamber to the cleaning".
- **Vehicle-size doors, for contrast.** The Greenbrier's largest weighed more than 28 short tons and measured 12 ft 3 in × 15 ft; its doors were 19.5 in thick (Wikipedia, *Project Greek Island*, VERIFIED). These are not personnel doors.

How they are left now:
- **Museums: open and propped.** The Titan II doors stand open for tours (ref 3). The Delta-01 door is open on a shim, its stop on the wall (refs 8, 9). The Diefenbunker's doors are open, worn to rust at the edges, with a steel block on the floor (refs 11, 12).
- **Swiss shelters: kept working.** The Zürich card says the shelter is checked every five years by the municipality, with inspection dates up to 2010 (ref 14, partly legible). Open doors rest on a wooden block (ref 13).
- **Abandoned or reused.** At Kose the door hangs open and rusted in a raw, board-marked concrete reveal (ref 15). The Johannes shelter in Stockholm is "with its detonation doors removed" (Commons description, VERIFIED). Prague's Parukářka is painted and covered in graffiti, its door open (ref 16).
- **In service.** The Washington Examiner reported crews leaving the door open, and the rule that "the blast doors are never to be left open if one of the crew members inside is asleep" (VERIFIED).

### Not verified

- **Titan II leaf:** width, height and thickness, hinge form, pin count and size, and the paint's name. Only the weight, the build, the rating and the pins on both jambs are verified.
- **Minuteman LCC door:**
  - Not found: the clear opening, the frame's depth and section, and the hinge pin diameter. The lock pins' diameter and stroke are estimates only (rows 15–16).
  - "12 hydraulically operated steel pins" for a command-post door appeared only in a search summary (SEARCH-ONLY).
  - The visitor-centre door photographed by Jud McCranie is a full-size replica (nps.gov, VERIFIED), so it was not used for measurement.
- **Diefenbunker:** the weight (2 t vs 1.8 t) and thickness (14 vs about 15 in) disagree between popular sources. Which photographed door is the personnel door and which the freight door was not settled; ref 12's sign reads "OPEN AND CLOSE FREIGHT DOORS SLOWLY".
- **Swiss PT:**
  - Not found: the weight and the leaf's outer size.
  - The hinge count is known only from photographs (two).
  - The figures come from the 2023 TPH-19; the 1960s–70s TWS documents were not found.
- **Soviet ДЗГ of the 1950s–60s with lever dogs (no wheel):** no maker's sheet or standard was found. The ДУ figures are from a current catalogue, and the catalogues disagree (620 vs 745 kg).
- **Swedish skyddsrum doors:** nothing found. The Commons Sweden category holds only vehicle-size detonation doors; one at Katarinaberget is captioned at about 51,400 kg.
- **Which side the leaf hangs on:** the general rule (it seats toward the frame) is VERIFIED for current US doors (ref 20). That each historical door hung this way is an ESTIMATE from photos.
- **Frame depth:** no section drawing was found. The deep reveals at Kose and Prague and the deep jamb at Delta-01 were seen, not measured.

### Sources

- https://commons.wikimedia.org/wiki/File:Blast_Door_(6109621515).jpg
- https://commons.wikimedia.org/wiki/File:Titan_Missile_Museum_(6837064292).jpg
- https://commons.wikimedia.org/wiki/File:Titan_Missile_Museum_-_corridor.jpg
- https://commons.wikimedia.org/wiki/File:Open_Blast_Door_6_(27317702038).jpg
- https://commons.wikimedia.org/wiki/File:Blast_door,_lugs_extended,_looking_east_-_Ellsworth_Air_Force_Base,_Delta_Flight,_Launch_Control_Facility,_County_Road_CS23A,_North_of_Exit_127,_Interior,_Jackson_County,_SD_HAER_SD-50-A-54.tif
- https://commons.wikimedia.org/wiki/File:Blast_door,_lugs_retracted,_looking_east_-_Ellsworth_Air_Force_Base,_Delta_Flight,_Launch_Control_Facility,_County_Road_CS23A,_North_of_Exit_127,_Interior,_Jackson_County,_SD_HAER_SD-50-A-55.tif
- https://commons.wikimedia.org/wiki/File:Interior_side_of_blast_door,_looking_north_-_Ellsworth_Air_Force_Base,_Delta_Flight,_Launch_Control_Facility,_County_Road_CS23A,_North_of_Exit_127,_Interior,_Jackson_County,_SD_HAER_SD-50-A-56.tif
- https://commons.wikimedia.org/wiki/File:Blast_door_closed,_break-in_kit_on_left,_looking_east._-_Ellsworth_Air_Force_Base,_Delta_Flight,_Launch_Control_Facility,_County_Road_CS23A,_North_of_Exit_127,_Interior,_Jackson_County_HAER_SD-50-A-87.tif
- https://www.loc.gov/pictures/item/sd0074/ (HAER SD-50-A; loc.gov refused automated fetches, so it was read through Commons)
- https://commons.wikimedia.org/wiki/File:Delta-01_Blast_Door_(7ea3a8c8-16bc-44e3-91f6-11687da0b948).tif
- https://commons.wikimedia.org/wiki/File:Blast_door_PA110374.jpg
- https://commons.wikimedia.org/wiki/File:Blast_Door_Pins.png
- https://commons.wikimedia.org/wiki/File:LCC_Blast_Door_1.png (viewed, not listed)
- https://commons.wikimedia.org/wiki/File:Minuteman_silo_blast_door,_side.jpg (viewed; a replica)
- https://commons.wikimedia.org/wiki/File:TUNNEL_JUNCTION_VESTIBULE._BLAST_DOOR._VIEW_TO_WEST._-_Minuteman_III_ICBM_Launch_Control_Facility_November-1,_1.5_miles_North_of_New_Raymer_and_State_Highway_14,_New_Raymer,_HAER_COLO,62-NERAY.V,1-19.tif (viewed; two hand wheels)
- https://commons.wikimedia.org/wiki/File:LAUNCH_CONTROL_CAPSULE._BLAST_DOOR_TO_ENTRY._VIEW_TO_NORTH._-_Minuteman_III_ICBM_Launch_Control_Facility_November-1,_1.5_miles_North_of_New_Raymer_and_State_Highway_14,_New_HAER_COLO,62-NERAY.V,1-23.tif (viewed; inner face, latch lever)
- https://commons.wikimedia.org/wiki/File:Blast_door_minot_AFB,_ND.JPG (viewed; 10-ton outer door, hand wheel)
- https://commons.wikimedia.org/wiki/File:Greenbrier_Bunker_entrance_from_the_Colonial_Hall.jpg (viewed; vehicle door, hand wheel)
- https://commons.wikimedia.org/wiki/File:DSC01347_-_Blast_Door_(43802928415).jpg
- https://commons.wikimedia.org/wiki/File:DSC01343_-_Blast_Doors_(29775020557).jpg
- https://commons.wikimedia.org/wiki/File:Swiss_Civil_Defense_Bunker_(15710856390).jpg
- https://commons.wikimedia.org/wiki/File:Riegel_der_Beton-Tür_eines_Schutzraumes_in_Zürich.jpg
- https://commons.wikimedia.org/wiki/File:Sas_d_entre_abris_antiatomique.JPG (viewed, not listed)
- https://commons.wikimedia.org/wiki/File:Kose_varjend.JPG
- https://commons.wikimedia.org/wiki/File:Bunkr_Parukářka,_těžší_dveře.jpg
- https://www.geograph.org.uk/photo/5267046 (York Cold War Bunker; viewed, not listed)
- https://commons.wikimedia.org/wiki/File:Johannes_skyddsrum_2012a.jpg
- https://commons.wikimedia.org/wiki/File:Katarinabergets_skyddsrum_2012f.jpg
- https://commons.wikimedia.org/wiki/Category:Blast_doors
- https://commons.wikimedia.org/wiki/Category:Titan_Missile_Museum
- https://npgallery.nps.gov/NRHP/GetAsset/NHLS/92001234_text
- https://www.nps.gov/media/video/view.htm?id=4B0EC619-B9DB-0FC1-63BA1D6A60142C30
- https://www.nps.gov/places/delta-01.htm
- https://www.nps.gov/mimi/planyourvisit/vc-exhibits.htm
- https://cryptome.org/eyeball/n1/n1-eyeball.htm
- https://legacy.wbdg.org/FFC/DOD/UFGS/UFGS%2008%2039%2054.pdf
- https://titanmissilemuseum.org/?p=223
- https://nonplused.org/panos/titan_missile/06_blast_lock_entry/index.html
- https://en.wikipedia.org/wiki/1980_Damascus_Titan_missile_explosion
- https://www.arkansasheritage.com/docs/default-source/ahpp-documents/sandwiching-tour-scripts/titan-ii-tour-by-ken-grunewald-sept-2015ca823c27-a739-4c4e-9b41-416f5baffa4f.pdf
- https://www.sz.ch/sicherheitsdepartement/amt-fuer-militaer-feuer-und-zivilschutz/schutzbauten/schutzraum-bauen/abschluesse.html/8756-8758-8802-9496-10084-10257-10306-10274
- https://www.babs.admin.ch/dam/de/sd-web/b3mfmfajan7s/tph19-de.pdf
- https://www.omchs-rezerv.ru/oborudovanie2/product/view/14/54
- https://hkz.ru/catalog/collective-protection/protective-hermetic-doors-menu/259-protective-hermetic-door-du
- https://www.loveproperty.com/gallerylist/254855/inside-the-diefenbunker-the-secret-cold-war-bunker-built-to-protect-canada
- https://davescoldwarcanada.com/?p=1749
- https://en.wikipedia.org/wiki/Project_Greek_Island
- https://www.washingtonexaminer.com/policy/national-security/1458545/nuclear-officers-napped-with-blast-door-left-open/
- Search summaries only (SEARCH-ONLY): legionmagazine.com/blast-from-the-past (1.8 t), canada.constructconnect.com (about 15 in), scribd.com PIP ARS08390 (doors open outward and seat), and the Washington Examiner's 12 hydraulic pins.
