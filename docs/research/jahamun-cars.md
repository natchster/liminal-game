# Research: the cars on the road — the models' own colours, and the city's taxis

Research note, 2026-12-27, for the brief "give the cars at least five colours each, matching the real models', and vary them by the run's seed" (W26 of [`../plan/WAY_IN.md`](../plan/WAY_IN.md); the models are W21's, the Kia K5 DL3 and the Sportage R, SL). Every claim links a page I opened. **[est]** marks my own estimate or reading, with no source. The swatches' hex values are the game's own, read by eye for a night's paint under the tunnel's lamps.

## 1. The sedan: the K5 DL3's six

The third-generation K5 (DL3, launched 2019-12) came in six exterior colours, by Kia's own colour table as a rental firm reproduced it: Snow White Pearl (스노우 화이트 펄), Steel Grey (스틸 그레이), Interstellar Grey (인터스텔라 그레이), Yacht Blue (요트 블루), Gravity Blue (그래비티 블루) and Aurora Black Pearl (오로라 블랙 펄) — [하렌카, 2020-01](https://m.blog.naver.com/inacar/221762295418), its images credited to 기아자동차.

- **The greys** are two: Steel Grey "a light grey near silver", Interstellar Grey "a dark grey near mouse-grey" (the same page). **Gravity Blue** "a navy with the blue taken out of it"; **Yacht Blue** much brighter, "the blue of the sea seen from a yacht on a clear summer's day", and the 1.6 turbo's own colour only (the same page).
- **Black** is the colour most chosen of Kia's K-series sedans, the page says; the K5's own image colour was Yacht Blue.
- The game's shares [est], leaning on section 4: white 35, black 25, Interstellar 15, Steel 15, Gravity Blue 5, Yacht Blue 5 (the blues bound to one engine each, and rare on the road).

## 2. The SUV: the Sportage R's nine

The Sportage R (SL, launched 2010-03) came in nine exterior colours: six new — Techno Orange (테크노 오렌지), Electronic Yellow (일렉트로닉 옐로우), Vintage Blue (빈티지 블루), Sand Track (샌드 트랙), Mineral Silver (미네랄 실버) and Signal Red (시그널 레드) — over three carried from the model before: Bright Silver (은빛 실버), Clear White (순백색) and Cherry Black (체리 흑색) — [Newsis, 2010-03-23](https://www.newsis.com/view/NISX20100323_0004713094), the launch's press conference. A dealer's 2012 model-year list has eight of them, Electronic Yellow gone — [tnt motors, 2012](https://blog.naver.com/tnt_motors/30133883855?viewType=pc). Kia's own price list for 더 뉴 스포티지R names five with their paint codes — Mineral Silver (E6S), Clear White (UD), Bright Silver (A3D), Cherry Black (9P), Vintage Blue (BAH) — [Kia, the R's price list](https://www.kia.com/content/dam/kwcms/kr/ko/files/RSL/price/price_sportage-r.pdf).

- The game takes eight: all but Electronic Yellow, a show colour of the launch [est]. Its shares [est]: white 30, black 25, Bright Silver 15, Mineral Silver 10, Vintage Blue 7, Sand Track 5, Signal Red 4, Techno Orange 4.

## 3. The taxis: Seoul's own

- Seoul brought in the orange (꽃담황토색) as its taxi colour in 2010, mandatory for the corporate taxis (법인택시) only — the private taxis (개인택시) could not be made to wear it. From 2021-01-01 a corporate taxi may choose white, silver (은색) or the orange, as the private ones could — [Seoul Metropolitan Government, 2021-01-05](https://news.seoul.go.kr/traffic/archives/504753). The platform taxis (카카오T 블루 and the like) wear their brands' own colours since the 2021 law [the same page, on the platform franchise taxis' freed livery].
- The deluxe taxis (모범택시) are black, the general and private ones silver, white and other colours — [a Seoul driver's blog, 2010](https://m.blog.naver.com/starshow88/116004099) [a blog; the regulation itself not opened].
- The game's taxi is the K5's body (W9's choice, before the models were the real ones); that K5s serve Seoul as private and corporate taxis is **[unverified]**. Its palette [est]: the city's orange as W15 drew it, the most of them (45); white and silver as the 2021 rule allows (20, 15); and the private taxis' own black and dark grey (10, 10).

## 4. How often each, on Korea's roads

Axalta's 2024 report: Korea's three most bought colours are white (33%), grey (26%) and black (14%); silver fell from 12% in 2015 to 3%; the chromatic colours are 24% of the road — blue 10%, red 5%, green 4% — against the global trend — [Yonhap, 2025-06-22](https://www.yna.co.kr/view/AKR20250621038900003). For 2021 the same report had white at 32% of Korea's cars — [모빌리티SK on Axalta, 2021](https://m.blog.naver.com/mobilitysk/223836423705).

- The game's roads keep that shape [est]: three of four cars white, black or a grey; the blues and the signature colours the few. A car's paint is a function of the run's seed, its lane and its count (`jahamun::cars::paint_of`), dealt over these shares, so two runs meet two roads.

## 5. What the game takes

| Kind | The paints (hex, share) | Source |
|---|---|---|
| Sedan (the K5 DL3) | Snow White Pearl `e4e5e2` 35; Aurora Black Pearl `121316` 25; Interstellar Grey `3b3f44` 15; Steel Grey `6b7075` 15; Gravity Blue `243b63` 5; Yacht Blue `3f5a74` 5 | section 1 |
| SUV (the Sportage R) | Clear White `e9e9e6` 30; Cherry Black `131315` 25; Bright Silver `b8bbbd` 15; Mineral Silver `8b9092` 10; Vintage Blue `3d5368` 7; Sand Track `bfae90` 5; Signal Red `a01c20` 4; Techno Orange `d0641c` 4 | section 2 |
| Taxi (the K5's body) | the city's orange `d9902f` 45; Snow White Pearl `e4e5e2` 20; a taxi silver `b8bbbd` 15; Aurora Black Pearl `121316` 10; Interstellar Grey `3b3f44` 10 | section 3 |

The hexes are [est]: flat sRGB for a Phong paint whose specular the tunnel's lamps catch, each read from its name and description rather than sampled from a photograph.
