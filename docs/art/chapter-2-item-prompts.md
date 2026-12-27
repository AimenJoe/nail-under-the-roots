# 2장 물건 아이콘 — 나노바나나 프롬프트(2026-12-10)

2장의 주인 장신구(systems S7 출발안)와 지역 무기(발견한 굴 첫 완주, 캐릭터마다)의 아이콘. 1장 장신구·무기와 같은 틀(16칸 한 줄, 가방 칸·획득 창·바닥이 같은 그림 — `docs/art/hub-sprite-prompts.md` 시트 G·H).
각 프롬프트는 **새 대화**에서 **통째로** 붙여 넣는다. 받은 원본은 적힌 이름으로 `tools/art/sources/ai/sprites/`에 두면 ✦를 `strip_logo.py`로 지우고 칸으로 옮긴다.

**옮김(2026-12-15, 0412): H6 앞 셋**(두두의 깃·다루의 이빨 조각·까치 고리 → `charms.png` 27~29). 어치의 푸른 깃은 30(0423), 줄 타래는 31(2026-12-22, 0476) — H6 다섯을 다 옮겼다.

**받음(2026-12-10): H6·G6 둘 다** — 원본만 두었다(✦는 `strip_logo.py <경로>`로 지움). 칸으로 옮기는 것은 그 장신구·무기를 표(`equipment::CHARMS`·`WEAPONS`)에 더할 때 — G6 다섯은 0452에 표·칸으로 옮겼다.

| 시트 | 무엇 | 받을 이름 | 붙일 그림 |
|---|---|---|---|
| H6 | 주인 장신구 다섯 | `charm_h6_v1.png` | `ref/ref_hub_style.png`(마젠타) |
| G6 | 지역 무기 다섯 | `gear_g6_v1.png` | `ref/ref_hub_style.png`(마젠타) |
| G7 | 수관 굴의 무기 넷(0458) | `gear_g7_v1.png` | `ref/ref_hub_style.png`(마젠타) + 받은 G6 원본 `gear_g6_v1.png`(같은 크기로 맞추게) |
| G8 | 정원 돌담 굴의 무기 넷(0463) | `gear_g8_v1.png` | `ref/ref_hub_style.png`(마젠타) + 받은 G7 원본 `gear_g7_v1.png`(같은 크기로 맞추게) |

## 정한 것(생김새 — 효과 수치는 만들 때)
- 주인 장신구: 효과는 systems S7 출발안 그대로. 생김새만 여기서 정한다.
  황새 깃(두두, 언덕 — 바람에 절반만 밀린다) · 비버 이빨 조각(다루, 물가 숲 — 부술 것과 구멍에 두 배) · 까치 고리(셋째 지역 — 떨어진 것을 멀리서 줍는다) · 어치의 푸른 깃(토리, 잊힌 정원 — 야영에서 쉴 때 산딸기 하나) · 줄 타래(그물과 줄에서 느려지지 않는다).
  - 황새 깃은 언덕 무기 "황새 깃 각반"과 겹치지 않게 **깃 한 장 + 검은 끝**, 어치 깃은 **짧고 넓은 파랑 줄무늬**로 실루엣을 가른다.
- 지역 무기(느낌만 — 타 수·수치는 0373 뒤 만들 때 `moveset.rs`):
  - 콩이의 언덕 무기 **풀뿌리 투구**(풀뿌리 굴 첫 완주 — 지금 `hill_weapon(Bash)`가 비어 있다): 엮은 풀뿌리, 가볍다.
  - 물가 숲 "바위 밑 굴(물길)" 첫 완주 — Naïl **가재 집게**(마지막 타가 집어 끌어당긴다) · 모모 **갈대 각반**(길게 닿는 차기) · 도토 **물수제비 돌**(바닥에 한 번 튀어 다음 적까지) · 콩이 **말조개 투구**(단단하고 미끄러지게 민다).
- 바탕은 둘 다 마젠타: 분홍·보라가 든 물건이 없다(가재는 붉은 대신 주황 갈색, 조개 안쪽은 분홍 대신 크림색으로 적었다).

## H6 — 주인 장신구 다섯(마젠타 판)
```
Draw five new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD: big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each icon is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick.
Each icon is a small keepsake that a little forest animal would carry. The five must be easy to tell apart by SILHOUETTE, not only by color.
Do NOT use pink or purple in any of the items.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, five items well separated, no text, no shadows, no glow, no sparkles.
Every icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no hands, no characters.
1. Stork feather: one long white feather standing diagonally, with a thick solid black tip and a short cream quill at the bottom.
2. Beaver tooth chip: one big chisel-shaped beaver front tooth, bright orange on the front, cream at the back, with a flat square cutting edge at the bottom.
3. Magpie ring: one thick shiny silver ring, with a short black-and-white feather tied to one side of it with a dark cord.
4. Jay's blue feather: one short, wide, rounded feather with three thick bright-blue and black stripes across it and a white tip.
5. Twine skein: one fat oval bundle of tan hemp twine wound round and round, pinched in the middle by one thick dark-brown band, with one short loose end hanging down.
```
- 들어갈 곳: `tools/art/charms_ai.py` → `charms.png` 칸 27~(1.0.x의 콩이 셋 24~26 뒤), `art::CHARM_H`.

## G6 — 지역 무기 다섯(마젠타 판)
```
Draw five new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD: big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each icon is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick.
Each icon is ONE small piece of gear for a little forest animal. The five must be easy to tell apart by SILHOUETTE, not only by color.
Do NOT use pink, red or purple in any of the items.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, five items well separated, no text, no shadows, no glow, no sparkles.
Every icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No heads, no legs, no characters, no ground.
1. Grass-root helmet: a small round dome helmet seen from the side, front pointing right, woven from thick pale-tan grass roots in a criss-cross pattern, with one short tuft of green grass sticking up on top.
2. Mussel-shell helmet: one big oval freshwater mussel shell worn as a helmet, seen from the side, front pointing right, dark olive-brown with two thick lighter bands, and a smooth cream-white rim along the bottom edge.
3. Crayfish pincer: one big orange-brown crayfish pincer claw, wide open like a V, with a thick bumpy outer edge and a pale tan inner edge.
4. Reed leggings: one leg wrap made of thick green reed leaves wound around in a spiral into a short tube, with one long pointed reed leaf tip sticking up from the top.
5. Skipping stone: one flat oval grey river stone seen at a slight angle so it looks like a thick disk, smooth, with one pale highlight across the top.
```
- 들어갈 곳: `tools/art/gear_ai.py` → `gear.png` 칸 23~27(**넣음 0452** — 풀뿌리 투구 23·가재 집게 24·갈대 각반 25·물수제비 돌 26·말조개 투구 27), `art::GEAR_H`.

## G7 — 수관 굴의 무기 넷(마젠타 판, 0458)
나무 속 굴(수관, `errands::CANOPY_CAVE_KEY`) 첫 완주 — Naïl **말벌 침 발톱**(등 뒤에서 치면 두 배) · 모모 **휘는 가지 각반**(차면 튕겨 물러난다) · 도토 **단풍 씨앗**(끝에서 떠 있다) · 콩이 **하늘소 뿔 투구**(마무리가 등 뒤로 넘긴다). 그 굴에서 만나는 것들(말벌·하늘소·수관의 가지와 씨앗)의 몸에서.
분홍·빨강·보라가 든 물건이 없어 G6처럼 마젠타 바탕(단풍 씨앗은 붉은 단풍 대신 주황 갈색, 하늘소는 검정 대신 짙은 밤색으로 적었다 — 어두운 외곽선과 갈리게).
```
Draw four new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD: big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each icon is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick.
Each icon is ONE small piece of gear for a little forest animal. The four must be easy to tell apart by SILHOUETTE, not only by color.
Do NOT use pink, red or purple in any of the items.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, four items well separated, no text, no shadows, no glow, no sparkles.
Every icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No heads, no legs, no paws, no insects, no characters, no ground.
1. Wasp-sting claws: three short thick curved claws side by side, pointing up and to the right, each one striped in bright yellow and dark brown bands, the middle claw ending in one long sharp dark sting tip.
2. Springy bough leggings: one short tube made of a thick brown bark branch bent round into a ring and wrapped twice, with one fresh green leaf tied on the front and one short springy twig curling out of the top.
3. Maple seed: one maple "helicopter" seed: a round fat orange-tan seed at the bottom-left with ONE long wide wing sweeping up to the right, the wing lighter tan with three thick darker veins.
4. Longhorn-beetle helmet: a small round dome helmet seen from the side, front pointing right, glossy dark chestnut-brown with a few thick pale-cream spots, and two long thick curved horns rising from the front and sweeping back over the top, each horn made of four or five chunky segments.
```
- 들어갈 곳: `tools/art/gear_ai.py` → `gear.png` 칸 28~31(**넣음 0458** — 말벌 침 발톱 28·휘는 가지 각반 29·단풍 씨앗 30·하늘소 뿔 투구 31), `art::GEAR_H`의 끝 넷(13·12·14·12). 하늘소 투구는 뿔까지 넣으면 옆으로 넓어 키를 낮춘다(G6의 말조개처럼).

## G8 — 정원 돌담 굴의 무기 넷(마젠타 판, 0463)
돌담 굴(잊힌 정원, `errands::GARDEN_CAVE_KEY`) 첫 완주 — Naïl **사마귀 낫 발톱**(맞힌 적에게 둘째 날이 한 번 더) · 모모 **끈끈이 덧신**(마무리·강타 자리에 적만 느려지는 자국) · 도토 **진흙 덩이**(앞 적을 넘어 끝에서 철퍽) · 콩이 **도토리 깍정이 투구**(마무리·강타가 둘레를 바깥으로 밀어 세운다). 그 굴에서 만나는 것들(사마귀·민달팽이·돌담 밑 흙·참나무)의 몸에서.
분홍·빨강·보라가 든 물건이 없어 G6·G7처럼 마젠타 바탕. 깍정이 투구는 도토의 도토리(열매)와 갈리게 **비늘 결의 사발 + 짧은 꼭지**만(알맹이 없음), 진흙 덩이는 둥근 열매로 읽히지 않게 **납작하고 울퉁불퉁한 덩이 + 박힌 돌 둘**로 적었다.
```
Draw four new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD: big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each icon is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick.
Each icon is ONE small piece of gear for a little forest animal. The four must be easy to tell apart by SILHOUETTE, not only by color.
Do NOT use pink, red or purple in any of the items.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, four items well separated, no text, no shadows, no glow, no sparkles.
Every icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No heads, no legs, no paws, no insects, no characters, no ground.
1. Mantis-scythe claws: three short thick claws side by side, pointing up and to the right, in fresh leaf green with a lighter yellow-green edge, the front claw much longer and bent like a folded scythe blade with a row of three chunky teeth on its inner side.
2. Sticky slug sandals: one small round sandal seen from the side, a thick soft sole of glossy olive-green slime with two fat rounded drips hanging from its bottom edge, and one short woven-grass strap over the top.
3. Mud clod: one FLAT lumpy clod of wet dark-brown mud, wider than it is tall, with a lighter brown top, a bumpy uneven outline, and two small grey pebbles stuck in it.
4. Acorn-cup helmet: an upside-down acorn cup worn as a helmet, seen from the side: a wide round bowl in warm tan-brown covered with three rows of thick overlapping scales in a darker brown, and one short stubby stem sticking up from the very top. No acorn nut inside it.
```
- 들어갈 곳: `tools/art/gear_ai.py` → `gear.png` 칸 32~35(사마귀 낫 발톱 32·끈끈이 덧신 33·진흙 덩이 34·도토리 깍정이 투구 35, 지금은 빈 칸 — `art::GEAR_H`의 끝 넷이 0이라 옛 코드 그림), 받으면 `GEAR_H`에 키를 적는다(깍정이 투구는 옆으로 넓어 키를 낮춘다).

## H7 — 야영 자리의 짐 보따리(마젠타 판, 0475)
모닥불 곁에 놓이는 친구들의 짐: 누구로 걸을지 바꾸는 물건. 곁의 것들(좌판의 붉은 깔개·흰 지도 돌·나무 표지·노란 끈 막대)과 **색(푸른 보자기)과 윤곽(귀 둘 선 매듭 + 비스듬한 지팡이)**으로 갈린다.
```
Draw one new small prop in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

This prop is shown VERY SMALL in the game (about 16 pixels wide), so keep it SIMPLE and BOLD: big chunky shapes, at most 5 colors, a thick clear silhouette, NO thin lines, NO tiny details, NO texture. Use very large pixel blocks: the prop is only about 20 blocks wide, and EVERY part of it is at least 2 blocks thick.
Do NOT use pink, red or purple.
Background: solid pure MAGENTA (#FF00FF). No text, no ground, no shadow, no glow, no characters.
A traveler's bundle resting on the ground, seen slightly from above: a plump round cloth bundle in muted teal-blue, tied at the top with one big knot whose two cloth ears stick up left and right, and a short thick wooden walking stick leaning behind it from lower left to upper right.
```
- **받아 붙임(2026-12-25, 0490)**: `sprites/friends_pack_v1.png` → `camp_ai.py` → `camp.png` 칸 5(`art::CAMP_PACK`, 18×13). 그림이 없을 때만 코드 그림 `render/wild.rs draw_friends_pack`.
