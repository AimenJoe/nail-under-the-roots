# Steam 업적 등록표(0276 S2)

`src/achievements.rs`가 만든다 — 손으로 고치지 않는다(`cargo test write_steam_achievement_sheet -- --ignored`).
파트너 사이트 → Steamworks 설정 편집 → 통계 및 업적 → 업적 편집기 → Bulk Import/Export에 `achievements-definitions.csv`·`achievements-localization.csv`·`icons/*.png`를 한꺼번에 끌어다 놓는다(머리줄은 편집기에서 받은 틀과 대조). API 이름은 한 번 올리면 바꾸지 않는다. "숨김" = Steam의 Spoiler.

| # | API 이름 | 숨김 | 한국어 | English |
|---|---|---|---|---|
| 1 | `ACH_TUTORIAL` |  | **첫 굴** — 포포에게 싸우는 법을 배운다. | **First Burrow** — Learn how to fight from Popo. |
| 2 | `ACH_BORI_BACK` |  | **들쥐 대장** — 남쪽 공터의 대장을 이겨 보리를 되찾는다. | **Field Mouse Chief** — Beat the chief of the southern glade and bring Bori back. |
| 3 | `ACH_MOMO_FIRST_WIN` |  | **그 아이** — 첫 길 끝을 지키는 굴토끼를 이긴다. | **That Child** — Beat the rabbit guarding the end of the first path. |
| 4 | `ACH_MOMO_BACK` |  | **꽃이 피다** — 굴토끼를 세 번 이겨 마을로 데려온다. | **A Flower Blooms** — Beat the rabbit three times and bring her to the village. |
| 5 | `ACH_DOTO_BACK` |  | **뿌리 엉킨 곳** — 둘째 길 끝에서 청설모를 정신 차리게 한다. | **Tangled Roots** — Bring the squirrel at the second path's end back to its senses. |
| 6 | `ACH_SUSU_SPROUT_CLAWS` |  | **파는 손** — 첫 쉼터에서 수수에게 새싹 발톱을 받는다. | **Digging Hands** — Get the Sprout Claws from Susu at the first camp. |
| 7 | `ACH_KONGI_BACK` |  | **깊은 곳의 문** — 셋째 길 끝에서 아르마딜로를 정신 차리게 한다. | **The Deep Door** — Bring the armadillo at the third path's end back to its senses. |
| 8 | `ACH_DEEPEST_PLACE` |  | **가장 깊은 곳** — 셋째 길 끝, 가장 깊은 곳에 닿는다. | **The Deepest Place** — Reach the deepest place at the end of the third path. |
| 9 | `ACH_CLOVER_BACK` | 예 | **가족** — 굴토끼 옛 굴의 끝에서 토끼풀과 아기들을 깨운다. | **Family** — Wake Clover and her little ones at the end of the old rabbit warren. |
| 10 | `ACH_ALL_NEIGHBORS_BACK` | 예 | **모두 돌아왔다** — 실에 감겼던 이웃 다섯이 모두 마을로 돌아온다. | **Everyone's Home** — Bring all five neighbors who were bound by the threads back to the village. |
| 11 | `ACH_TRUE_ENDING` | 예 | **마지막 꽃** — 잊힌 씨앗을 가장 깊은 곳에 심는다. | **The Last Bloom** — Plant the forgotten seed in the deepest place. |
| 12 | `ACH_ALL_MEMORIES` | 예 | **실의 기억** — 실의 기억 여섯 조각을 모두 본다. | **Threads of Memory** — See all six threads of memory. |
| 13 | `ACH_SIDE_BURROW` | 예 | **옆 굴** — 가장 깊은 곳 앞에서 다른 길을 골라 물길 굴로 내려간다. | **The Side Burrow** — At the door of the deepest place, take the other way down into the Waterway Burrow. |
| 14 | `ACH_MUMU_FREED` | 예 | **물길지기** — 물길 굴 끝에서 무무의 실을 풀어 준다. | **The Waterway Keeper** — Free Mumu from the threads at the end of the Waterway Burrow. |
| 15 | `ACH_MOMO_DEEPEST` | 예 | **꽃잎을 따라** — 모모와 함께 가장 깊은 곳에 닿는다. | **Following the Petal** — Reach the deepest place with Momo. |
| 16 | `ACH_DOTO_DEEPEST` | 예 | **묻어 둔 길** — 도토와 함께 가장 깊은 곳에 닿는다. | **The Buried Way** — Reach the deepest place with Doto. |
| 17 | `ACH_KILLS` |  | **땅속 사냥꾼** — 물든 이웃 200마리를 쓰러뜨린다. | **Underground Hunter** — Defeat 200 tainted neighbors. |
| 18 | `ACH_BURST_KILLS` |  | **땅울림** — 솟구치기로 50마리를 쓰러뜨린다. | **Ground Rumble** — Defeat 50 with a burst out of the ground. |
| 19 | `ACH_PARRIES` |  | **빛나는 발톱** — 패링을 60번 한다. | **Shining Claws** — Parry 60 times. |
| 20 | `ACH_HEAVY_HITS` |  | **땅을 울리는 발톱** — 강공격을 150번 맞힌다. | **Earth-Shaking Claws** — Land 150 heavy strikes. |
| 21 | `ACH_FINISHERS` |  | **마지막 타** — 발톱 마지막 타를 100번 맞힌다. | **Final Blow** — Land the last claw hit 100 times. |
| 22 | `ACH_MOMO_BOWLING` | 예 | **스트라이크!** — 모모로 날려 보낸 적을 다른 적에 20번 부딪힌다. | **Strike!** — As Momo, send a foe flying into another foe 20 times. |
| 23 | `ACH_CHESTS` |  | **저장고 털이** — 상자를 25개 연다. | **Pantry Raider** — Open 25 chests. |
| 24 | `ACH_BREAKABLES` |  | **와장창** — 굴에서 부술 수 있는 것을 30개 부순다. | **Crash and Smash** — Break 30 breakable things in the burrows. |
| 25 | `ACH_FALLS` |  | **쓰러져도** — 10번 쓰러지고 다시 일어난다. | **Even If I Fall** — Fall 10 times and get back up. |
| 26 | `ACH_BESTIARY` |  | **낯익은 얼굴들** — 도감에 이웃 10종을 적는다. | **Familiar Faces** — Note 10 kinds of neighbors in the bestiary. |
| 27 | `ACH_TALENTS` |  | **자라는 재주** — 재주 넷을 깨운다. | **Growing Skills** — Awaken four skills. |
| 28 | `ACH_DREAM_RUSH` | 예 | **끝나지 않는 실** — 넷을 이어서 꾸는 꿈을 끝까지 깬다. | **Endless Thread** — Clear the dream of all four in a row. |
| 29 | `ACH_VILLAGE_DECOR` |  | **북적이는 마을** — 포포의 꾸미기 6개를 다 산다. | **Bustling Village** — Buy all 6 of Popo's decorations. |
| 30 | `ACH_FIRST_KNOT` |  | **첫 매듭** — 실뜨기 1단계로 가장 깊은 곳에 닿는다. | **First Knot** — Reach the deepest place on Cat's Cradle level 1. |
| 31 | `ACH_ROOT_DOOR` | 예 | **뿌리 문 너머** — 큰 나무 뒤의 뿌리 문을 지나 들판에 선다. | **Past the Root Door** — Go through the root door behind the great tree and stand in the fields. |
| 32 | `ACH_HILL_HOME` | 예 | **원정대 귀환** — 길 잃은 무리를 찾아 길머리로 돌아온다. | **The Expedition Returns** — Find the lost flock and come back to the trailhead. |
| 33 | `ACH_FIGHT_TOGETHER` | 예 | **맞잡은 손** — 모모와 처음으로 함께 친다. | **Hand in Hand** — Strike together with Momo for the first time. |
| 34 | `ACH_CREEK_BACK` | 예 | **돌아온 개울** — 물가 숲의 물을 막은 둑을 찾아가 마른 개울에 물을 돌려준다. | **The Creek Comes Back** — Find the dam in Waterside Wood and give the dry creek its water. |
| 35 | `ACH_CANOPY_LIFT` | 예 | **다시 오르는 바구니** — 윗마을과 아랫마을을 잇는 새 승강대를 세운다. | **Going Up Again** — Build a new lift that joins the upper village and the lower. |
| 36 | `ACH_GARDEN_OAK` | 예 | **건네받은 자리** — 정원 참나무 곁에서, 오래 자리를 지킨 이의 이야기를 듣는다. | **A Place Handed On** — By the garden's oak, hear out the one who has long kept its places. |
| 37 | `ACH_GARDEN_SURVEY` | 예 | **꼬리표대로** — 돌담 어귀에 엉킨 풀 일곱을 꼬리표 자리에 갈라 꽂는다. | **By Their Tags** — Sort the seven tangled plants by the stone wall into their tagged spots. |
| 38 | `ACH_WIND_BRIDGE` | 예 | **바람 속 다리** — 바람 고개를 지나 줄다리 맞은편 끝에 선다. | **A Bridge in the Wind** — Cross the windy pass and stand at the far end of the rope bridge. |
| 39 | `ACH_FIELD_ENDING` | 예 | **이제 어디로** — 바람 너머까지 다녀와서 포포의 물음에 답한다. | **Where To Next** — Make it all the way Beyond the Wind and back, and answer Popo's question. |
| 40 | `ACH_NEW_PATHS` | 예 | **다시 걷는 길** — 다녀온 뒤에 난 새 길 넷을 걸어 본다. | **Walking It Again** — Walk the four new paths made since your trip. |

## 모든 언어

### `ACH_TUTORIAL`
- koreana: **첫 굴** — 포포에게 싸우는 법을 배운다.
- english: **First Burrow** — Learn how to fight from Popo.
- japanese: **はじめての穴** — ポポからたたかい方をおそわる。
- schinese: **第一个洞穴** — 跟波波学习战斗。
- tchinese: **第一個洞穴** — 跟波波學習戰鬥。
- brazilian: **Primeira toca** — Aprenda a lutar com o Popo.
- french: **Premier terrier** — Apprends à te battre avec Popo.
- spanish: **Primera madriguera** — Aprende a pelear con Popo.
- latam: **Primera madriguera** — Aprende a pelear con Popo.
- german: **Erster Bau** — Lerne bei Popo das Kämpfen.
- russian: **Первая нора** — Научись драться у Попо.
- polish: **Pierwsza nora** — Naucz się walczyć od Popo.

### `ACH_BORI_BACK`
- koreana: **들쥐 대장** — 남쪽 공터의 대장을 이겨 보리를 되찾는다.
- english: **Field Mouse Chief** — Beat the chief of the southern glade and bring Bori back.
- japanese: **ノネズミの親分** — 南の空き地の親分をやっつけて、ボリをとりもどす。
- schinese: **田鼠首领** — 打败南边空地的首领，把波利找回来。
- tchinese: **田鼠首領** — 打敗南邊空地的首領，把波利找回來。
- brazilian: **Chefe Rato-do-campo** — Vença o chefe da clareira do sul e traga o Bori de volta.
- french: **Chef des mulots** — Bats le chef de la clairière du sud et ramène Bori à la raison.
- spanish: **Jefe Ratón de Campo** — Vence al jefe del claro del sur y recupera a Bori.
- latam: **Jefe Ratón de Campo** — Vence al jefe del claro del sur y recupera a Bori.
- german: **Mäusehäuptling** — Besiege den Häuptling der Lichtung im Süden und hol Bori zurück.
- russian: **Староста полёвок** — Победи старосту южной поляны и верни Бори.
- polish: **Wódz myszy polnych** — Pokonaj wodza z południowej polany i sprowadź Bori z powrotem.

### `ACH_MOMO_FIRST_WIN`
- koreana: **그 아이** — 첫 길 끝을 지키는 굴토끼를 이긴다.
- english: **That Child** — Beat the rabbit guarding the end of the first path.
- japanese: **あの子** — 最初の道の先を守るアナウサギをやっつける。
- schinese: **那个孩子** — 打败守在第一条路尽头的穴兔。
- tchinese: **那個孩子** — 打敗守在第一條路盡頭的穴兔。
- brazilian: **Aquela menina** — Vença a coelha que guarda o fim da primeira trilha.
- french: **Cette petite** — Bats la lapine qui garde le bout du premier chemin.
- spanish: **Esa niña** — Vence a la coneja que guarda el final del primer camino.
- latam: **Esa niña** — Vence a la coneja que guarda el final del primer camino.
- german: **Die Kleine** — Besiege die Häsin, die das Ende des ersten Pfads bewacht.
- russian: **Та малышка** — Победи крольчиху, стерегущую конец первой тропы.
- polish: **Tamta mała** — Pokonaj królicę strzegącą końca pierwszej ścieżki.

### `ACH_MOMO_BACK`
- koreana: **꽃이 피다** — 굴토끼를 세 번 이겨 마을로 데려온다.
- english: **A Flower Blooms** — Beat the rabbit three times and bring her to the village.
- japanese: **花がひらく** — アナウサギを3回やっつけて、村へつれてくる。
- schinese: **花开了** — 打败穴兔三次，把她带回村子。
- tchinese: **花開了** — 打敗穴兔三次，把她帶回村子。
- brazilian: **A flor desabrocha** — Vença a coelha três vezes e traga-a para a vila.
- french: **Une fleur s'épanouit** — Bats la lapine trois fois et ramène-la au village.
- spanish: **La flor se abre** — Vence tres veces a la coneja y tráela a la aldea.
- latam: **La flor se abre** — Vence tres veces a la coneja y tráela a la aldea.
- german: **Eine Blume blüht** — Besiege die Häsin dreimal und bring sie ins Dorf.
- russian: **Цветок распустился** — Победи крольчиху трижды и приведи её в деревню.
- polish: **Kwiat rozkwita** — Pokonaj królicę trzy razy i przyprowadź ją do wioski.

### `ACH_DOTO_BACK`
- koreana: **뿌리 엉킨 곳** — 둘째 길 끝에서 청설모를 정신 차리게 한다.
- english: **Tangled Roots** — Bring the squirrel at the second path's end back to its senses.
- japanese: **根のからまる所** — 2本目の道の先で、キタリスの目をさまさせる。
- schinese: **树根缠结处** — 在第二条路的尽头，让松鼠清醒过来。
- tchinese: **樹根纏結處** — 在第二條路的盡頭，讓松鼠清醒過來。
- brazilian: **Raízes emaranhadas** — Faça o esquilo no fim da segunda trilha voltar a si.
- french: **Racines emmêlées** — Ramène à la raison l'écureuil du bout du deuxième chemin.
- spanish: **Raíces enredadas** — Haz que la ardilla del final del segundo camino vuelva en sí.
- latam: **Raíces enredadas** — Haz que la ardilla del final del segundo camino vuelva en sí.
- german: **Wurzelgewirr** — Bring das Eichhörnchen am Ende des zweiten Pfads wieder zur Vernunft.
- russian: **Спутанные корни** — Приведи в чувство белку в конце второй тропы.
- polish: **Splątane korzenie** — Przywróć zmysły wiewiórce z końca drugiej ścieżki.

### `ACH_SUSU_SPROUT_CLAWS`
- koreana: **파는 손** — 첫 쉼터에서 수수에게 새싹 발톱을 받는다.
- english: **Digging Hands** — Get the Sprout Claws from Susu at the first camp.
- japanese: **ほる手** — 最初の休み場で、ススから新芽のツメをもらう。
- schinese: **挖土的手** — 在第一个营地，从苏苏那里得到嫩芽之爪。
- tchinese: **挖土的手** — 在第一個營地，從蘇蘇那裡得到嫩芽之爪。
- brazilian: **Mãos de cavar** — Receba as Garras de broto da Susu no primeiro refúgio.
- french: **Mains qui creusent** — Reçois les Griffes de pousse de Susu au premier refuge.
- spanish: **Manos para cavar** — Recibe las Garras de brote de Susu en el primer refugio.
- latam: **Manos para cavar** — Recibe las Garras de brote de Susu en el primer refugio.
- german: **Grabende Hände** — Hol dir im ersten Lager bei Susu die Sprosskrallen.
- russian: **Копающие лапки** — Получи когти-ростки у Сусу на первом привале.
- polish: **Łapki do kopania** — Odbierz kiełkowe pazury od Susu w pierwszym obozie.

### `ACH_KONGI_BACK`
- koreana: **깊은 곳의 문** — 셋째 길 끝에서 아르마딜로를 정신 차리게 한다.
- english: **The Deep Door** — Bring the armadillo at the third path's end back to its senses.
- japanese: **深いところの門** — 3本目の道の先で、アルマジロの目をさまさせる。
- schinese: **深处之门** — 在第三条路的尽头，让犰狳清醒过来。
- tchinese: **深處之門** — 在第三條路的盡頭，讓犰狳清醒過來。
- brazilian: **A porta do fundo** — Faça o tatu no fim da terceira trilha voltar a si.
- french: **La porte du fond** — Ramène à la raison le tatou du bout du troisième chemin.
- spanish: **La puerta honda** — Haz que el armadillo del final del tercer camino vuelva en sí.
- latam: **La puerta honda** — Haz que el armadillo del final del tercer camino vuelva en sí.
- german: **Die tiefe Tür** — Bring das Gürteltier am Ende des dritten Pfads wieder zur Vernunft.
- russian: **Глубинная дверь** — Приведи в чувство броненосца в конце третьей тропы.
- polish: **Głębokie drzwi** — Przywróć zmysły pancernikowi z końca trzeciej ścieżki.

### `ACH_DEEPEST_PLACE`
- koreana: **가장 깊은 곳** — 셋째 길 끝, 가장 깊은 곳에 닿는다.
- english: **The Deepest Place** — Reach the deepest place at the end of the third path.
- japanese: **いちばん深いところ** — 3本目の道の先、いちばん深いところに着く。
- schinese: **最深处** — 在第三条路的尽头，到达最深处。
- tchinese: **最深處** — 在第三條路的盡頭，到達最深處。
- brazilian: **O lugar mais fundo** — Chegue ao lugar mais fundo, no fim da terceira trilha.
- french: **Le Tréfonds** — Atteins le Tréfonds, au bout du troisième chemin.
- spanish: **Lo más profundo** — Llega a lo más profundo, al final del tercer camino.
- latam: **Lo más profundo** — Llega a lo más profundo, al final del tercer camino.
- german: **Der tiefste Grund** — Erreiche den tiefsten Grund am Ende des dritten Pfads.
- russian: **Самая глубь** — Дойди до самой глуби в конце третьей тропы.
- polish: **Najgłębsze miejsce** — Dotrzyj do najgłębszego miejsca na końcu trzeciej ścieżki.

### `ACH_CLOVER_BACK`
- koreana: **가족** — 굴토끼 옛 굴의 끝에서 토끼풀과 아기들을 깨운다.
- english: **Family** — Wake Clover and her little ones at the end of the old rabbit warren.
- japanese: **家族** — アナウサギの古い巣穴の奥で、クローバーと子どもたちを起こす。
- schinese: **家人** — 在穴兔旧洞的尽头唤醒三叶草和孩子们。
- tchinese: **家人** — 在穴兔舊洞的盡頭喚醒三葉草和孩子們。
- brazilian: **Família** — Acorde Trevo e seus filhotes no fim da antiga toca dos coelhos.
- french: **Famille** — Réveille Trèfle et ses petits au bout du vieux terrier des lapins.
- spanish: **Familia** — Despierta a Trébol y a sus crías al final de la vieja madriguera de los conejos.
- latam: **Familia** — Despierta a Trébol y a sus crías al final de la vieja madriguera de los conejos.
- german: **Familie** — Wecke Klee und ihre Kleinen am Ende des alten Kaninchenbaus.
- russian: **Семья** — Разбуди Клевер и её малышей в конце старой кроличьей норы.
- polish: **Rodzina** — Obudź Koniczynkę i jej maluchy na końcu starej króliczej nory.

### `ACH_ALL_NEIGHBORS_BACK`
- koreana: **모두 돌아왔다** — 실에 감겼던 이웃 다섯이 모두 마을로 돌아온다.
- english: **Everyone's Home** — Bring all five neighbors who were bound by the threads back to the village.
- japanese: **みんな帰ってきた** — 糸にからまれていたご近所さん5人が、みんな村に帰ってくる。
- schinese: **大家都回来了** — 让曾被丝线缠住的五位邻居全部回到村子。
- tchinese: **大家都回來了** — 讓曾被絲線纏住的五位鄰居全部回到村子。
- brazilian: **Todos em casa** — Traga de volta à vila os cinco vizinhos que estavam presos pelos fios.
- french: **Tous rentrés** — Ramène au village les cinq voisins qui étaient pris dans les fils.
- spanish: **Todos en casa** — Trae de vuelta a la aldea a los cinco vecinos que estaban atados por los hilos.
- latam: **Todos en casa** — Trae de vuelta a la aldea a los cinco vecinos que estaban atados por los hilos.
- german: **Alle daheim** — Bring alle fünf Nachbarn, die von den Fäden gefangen waren, ins Dorf zurück.
- russian: **Все дома** — Верни в деревню всех пятерых соседей, опутанных нитями.
- polish: **Wszyscy w domu** — Sprowadź do wioski wszystkich pięciu sąsiadów spętanych nićmi.

### `ACH_TRUE_ENDING`
- koreana: **마지막 꽃** — 잊힌 씨앗을 가장 깊은 곳에 심는다.
- english: **The Last Bloom** — Plant the forgotten seed in the deepest place.
- japanese: **さいごの花** — 忘れられた種を、いちばん深いところに植える。
- schinese: **最后的花** — 把被遗忘的种子种在最深处。
- tchinese: **最後的花** — 把被遺忘的種子種在最深處。
- brazilian: **A última flor** — Plante a semente esquecida no lugar mais fundo.
- french: **Ultime floraison** — Plante la graine oubliée au Tréfonds.
- spanish: **La última flor** — Planta la semilla olvidada en lo más profundo.
- latam: **La última flor** — Planta la semilla olvidada en lo más profundo.
- german: **Die letzte Blüte** — Pflanze den vergessenen Samen am tiefsten Grund.
- russian: **Последнее цветение** — Посади забытое семечко в самой глуби.
- polish: **Ostatnie kwitnienie** — Zasadź zapomniane nasionko w najgłębszym miejscu.

### `ACH_ALL_MEMORIES`
- koreana: **실의 기억** — 실의 기억 여섯 조각을 모두 본다.
- english: **Threads of Memory** — See all six threads of memory.
- japanese: **糸の記憶** — 糸の記憶を6つ、ぜんぶ見る。
- schinese: **丝线的记忆** — 看完全部六段丝线的记忆。
- tchinese: **絲線的記憶** — 看完全部六段絲線的記憶。
- brazilian: **Fios da memória** — Veja todos os seis fios da memória.
- french: **Fils de mémoire** — Voir les six fils de mémoire.
- spanish: **Hilos de memoria** — Ve los seis hilos de memoria.
- latam: **Hilos de memoria** — Ve los seis hilos de memoria.
- german: **Fäden der Erinnerung** — Sieh alle sechs Fäden der Erinnerung.
- russian: **Нити памяти** — Увидеть все шесть нитей памяти.
- polish: **Nici pamięci** — Zobacz wszystkie sześć nici pamięci.

### `ACH_SIDE_BURROW`
- koreana: **옆 굴** — 가장 깊은 곳 앞에서 다른 길을 골라 물길 굴로 내려간다.
- english: **The Side Burrow** — At the door of the deepest place, take the other way down into the Waterway Burrow.
- japanese: **となりの穴** — いちばん深い場所の手前で別の道をえらび、水みちの巣穴へおりる。
- schinese: **旁边的洞** — 在最深处前选另一条路，下到水路洞穴。
- tchinese: **旁邊的洞** — 在最深處前選另一條路，下到水路洞穴。
- brazilian: **A toca ao lado** — Diante do lugar mais fundo, escolha o outro caminho e desça à Toca do córrego.
- french: **Le terrier d'à côté** — Devant le Tréfonds, prends l'autre chemin et descends dans le Terrier des eaux.
- spanish: **La madriguera de al lado** — Ante lo más profundo, toma el otro camino y baja a la Madriguera del arroyo.
- latam: **La madriguera de al lado** — Ante lo más profundo, toma el otro camino y baja a la Madriguera del arroyo.
- german: **Der Nebenbau** — Nimm vor dem tiefsten Grund den anderen Weg hinab in den Bachbau.
- russian: **Соседняя нора** — Перед самой глубью выбери другой путь и спустись в нору у ручья.
- polish: **Nora obok** — Przed najgłębszym miejscem wybierz drugą drogę i zejdź do nory strumienia.

### `ACH_MUMU_FREED`
- koreana: **물길지기** — 물길 굴 끝에서 무무의 실을 풀어 준다.
- english: **The Waterway Keeper** — Free Mumu from the threads at the end of the Waterway Burrow.
- japanese: **水みちの番人** — 水みちの巣穴の奥で、ムムの糸をほどく。
- schinese: **水道守护者** — 在水路洞穴的尽头解开沐沐身上的丝。
- tchinese: **水道守護者** — 在水路洞穴的盡頭解開沐沐身上的絲。
- brazilian: **Quem guarda o córrego** — Solte Mumu dos fios no fim da Toca do córrego.
- french: **Les eaux gardées** — Libère Mumu de ses fils au bout du Terrier des eaux.
- spanish: **Quien guarda el arroyo** — Libera a Mumu de los hilos al final de la Madriguera del arroyo.
- latam: **Quien guarda el arroyo** — Libera a Mumu de los hilos al final de la Madriguera del arroyo.
- german: **Das gehütete Wasser** — Befreie Mumu am Ende des Bachbaus von den Fäden.
- russian: **Страж ручья** — Освободи Муму от нитей в конце норы у ручья.
- polish: **Strzeżony strumień** — Uwolnij Mumu od nici na końcu nory strumienia.

### `ACH_MOMO_DEEPEST`
- koreana: **꽃잎을 따라** — 모모와 함께 가장 깊은 곳에 닿는다.
- english: **Following the Petal** — Reach the deepest place with Momo.
- japanese: **花びらをたどって** — モモといっしょに、いちばん深い場所にたどりつく。
- schinese: **追随花瓣** — 和茉茉一起到达最深处。
- tchinese: **追隨花瓣** — 和茉茉一起到達最深處。
- brazilian: **Seguindo a pétala** — Chegue ao lugar mais profundo com a Momo.
- french: **Suivre le pétale** — Atteins le Tréfonds avec Momo.
- spanish: **Siguiendo el pétalo** — Llega a lo más profundo con Momo.
- latam: **Siguiendo el pétalo** — Llega a lo más profundo con Momo.
- german: **Dem Blütenblatt nach** — Erreiche mit Momo den tiefsten Grund.
- russian: **По следу лепестка** — Дойди до самой глуби с Момо.
- polish: **Śladem płatka** — Dotrzyj z Momo do najgłębszego miejsca.

### `ACH_DOTO_DEEPEST`
- koreana: **묻어 둔 길** — 도토와 함께 가장 깊은 곳에 닿는다.
- english: **The Buried Way** — Reach the deepest place with Doto.
- japanese: **うめておいた道** — ドトといっしょに、いちばん深い場所にたどりつく。
- schinese: **埋下的路** — 和多托一起到达最深处。
- tchinese: **埋下的路** — 和多托一起到達最深處。
- brazilian: **O caminho enterrado** — Chegue ao lugar mais profundo com o Doto.
- french: **Le chemin enterré** — Atteins le Tréfonds avec Doto.
- spanish: **El camino enterrado** — Llega a lo más profundo con Doto.
- latam: **El camino enterrado** — Llega a lo más profundo con Doto.
- german: **Der vergrabene Weg** — Erreiche mit Doto den tiefsten Grund.
- russian: **Закопанный путь** — Дойди до самой глуби с Дото.
- polish: **Zakopana droga** — Dotrzyj z Doto do najgłębszego miejsca.

### `ACH_KILLS`
- koreana: **땅속 사냥꾼** — 물든 이웃 200마리를 쓰러뜨린다.
- english: **Underground Hunter** — Defeat 200 tainted neighbors.
- japanese: **地中のかりうど** — 染まった近所を200ぴきたおす。
- schinese: **地下猎手** — 打倒200只被染上的邻居。
- tchinese: **地下獵手** — 打倒200隻被染上的鄰居。
- brazilian: **Caçador subterrâneo** — Derrote 200 vizinhos contaminados.
- french: **Chasse souterraine** — Bats 200 voisins corrompus.
- spanish: **Caza subterránea** — Derrota a 200 vecinos contaminados.
- latam: **Caza subterránea** — Derrota a 200 vecinos contaminados.
- german: **Jagd unter Tage** — Besiege 200 verhexte Nachbarn.
- russian: **Подземная охота** — Победи 200 опутанных соседей.
- polish: **Podziemne łowy** — Pokonaj 200 splątanych sąsiadów.

### `ACH_BURST_KILLS`
- koreana: **땅울림** — 솟구치기로 50마리를 쓰러뜨린다.
- english: **Ground Rumble** — Defeat 50 with a burst out of the ground.
- japanese: **じなり** — とびだしで50ぴきたおす。
- schinese: **地鸣** — 用冲出打倒50只。
- tchinese: **地鳴** — 用衝出打倒50隻。
- brazilian: **Tremor** — Derrote 50 emergindo da terra.
- french: **Terre qui gronde** — Bats-en 50 en jaillissant du sol.
- spanish: **Temblor de tierra** — Derrota a 50 emergiendo del suelo.
- latam: **Temblor de tierra** — Derrota a 50 emergiendo del suelo.
- german: **Grollende Erde** — Besiege 50 mit einem Ausbruch aus der Erde.
- russian: **Гул земли** — Победи 50 врагов, выпрыгнув из-под земли.
- polish: **Dudnienie ziemi** — Pokonaj 50 wrogów, wyskakując spod ziemi.

### `ACH_PARRIES`
- koreana: **빛나는 발톱** — 패링을 60번 한다.
- english: **Shining Claws** — Parry 60 times.
- japanese: **光るつめ** — はじきを60回する。
- schinese: **闪亮的爪子** — 弹开60次。
- tchinese: **閃亮的爪子** — 彈開60次。
- brazilian: **Garras brilhantes** — Apare 60 vezes.
- french: **Griffes brillantes** — Pare 60 fois.
- spanish: **Garras brillantes** — Desvía 60 veces.
- latam: **Garras brillantes** — Desvía 60 veces.
- german: **Glänzende Krallen** — Pariere 60-mal.
- russian: **Сияющие когти** — Парируй 60 раз.
- polish: **Lśniące pazury** — Sparuj 60 razy.

### `ACH_HEAVY_HITS`
- koreana: **땅을 울리는 발톱** — 강공격을 150번 맞힌다.
- english: **Earth-Shaking Claws** — Land 150 heavy strikes.
- japanese: **地をゆらすツメ** — 強いこうげきを150回当てる。
- schinese: **重击之爪** — 命中150次重击。
- tchinese: **重擊之爪** — 命中150次重擊。
- brazilian: **Garras que abalam a terra** — Acerte 150 golpes pesados.
- french: **Griffes qui ébranlent la terre** — Réussis 150 coups lourds.
- spanish: **Garras que sacuden la tierra** — Acierta 150 golpes fuertes.
- latam: **Garras que sacuden la tierra** — Acierta 150 golpes fuertes.
- german: **Erdbeben-Krallen** — Triff mit 150 schweren Hieben.
- russian: **Когти, сотрясающие землю** — Попади 150 тяжёлыми ударами.
- polish: **Pazury wstrząsające ziemią** — Traf 150 ciężkimi ciosami.

### `ACH_FINISHERS`
- koreana: **마지막 타** — 발톱 마지막 타를 100번 맞힌다.
- english: **Final Blow** — Land the last claw hit 100 times.
- japanese: **さいごの一打** — つめのさいごの打を100回当てる。
- schinese: **最后一下** — 爪子的最后一下命中100次。
- tchinese: **最後一下** — 爪子的最後一下命中100次。
- brazilian: **Golpe final** — Acerte o último golpe da garra 100 vezes.
- french: **Coup de grâce** — Place le dernier coup de griffe 100 fois.
- spanish: **Golpe final** — Acierta el último golpe de garra 100 veces.
- latam: **Golpe final** — Acierta el último golpe de garra 100 veces.
- german: **Letzter Hieb** — Lande den letzten Krallenhieb 100-mal.
- russian: **Последний удар** — Нанеси добивающий удар когтями 100 раз.
- polish: **Ostatni cios** — Zadaj ostatni cios pazurami 100 razy.

### `ACH_MOMO_BOWLING`
- koreana: **스트라이크!** — 모모로 날려 보낸 적을 다른 적에 20번 부딪힌다.
- english: **Strike!** — As Momo, send a foe flying into another foe 20 times.
- japanese: **ストライク！** — モモでふっとばした敵を、ほかの敵に20回ぶつける。
- schinese: **全中！** — 用茉茉把击飞的敌人撞向其他敌人20次。
- tchinese: **全中！** — 用茉茉把擊飛的敵人撞向其他敵人20次。
- brazilian: **Strike!** — Com a Momo, lance um inimigo contra outro 20 vezes.
- french: **Strike !** — Avec Momo, projette un ennemi sur un autre 20 fois.
- spanish: **¡Pleno!** — Con Momo, lanza a un enemigo contra otro 20 veces.
- latam: **¡Pleno!** — Con Momo, lanza a un enemigo contra otro 20 veces.
- german: **Alle neune!** — Schleudere als Momo 20-mal einen Gegner in einen anderen.
- russian: **Страйк!** — За Момо 20 раз запусти врага в другого врага.
- polish: **Wszystkie kręgle!** — Jako Momo wybij wroga w innego wroga 20 razy.

### `ACH_CHESTS`
- koreana: **저장고 털이** — 상자를 25개 연다.
- english: **Pantry Raider** — Open 25 chests.
- japanese: **くらあらし** — 箱を25こあける。
- schinese: **清空储藏室** — 打开25个箱子。
- tchinese: **清空儲藏室** — 打開25個箱子。
- brazilian: **Saque na despensa** — Abra 25 baús.
- french: **Pillage de réserve** — Ouvre 25 coffres.
- spanish: **Asalto a la despensa** — Abre 25 cofres.
- latam: **Asalto a la despensa** — Abre 25 cofres.
- german: **Vorräte plündern** — Öffne 25 Truhen.
- russian: **Набег на кладовые** — Открой 25 сундуков.
- polish: **Najazd na spiżarnie** — Otwórz 25 skrzyń.

### `ACH_BREAKABLES`
- koreana: **와장창** — 굴에서 부술 수 있는 것을 30개 부순다.
- english: **Crash and Smash** — Break 30 breakable things in the burrows.
- japanese: **ガッシャーン** — 巣穴でこわせるものを30こ こわす。
- schinese: **打碎它们** — 在洞穴里打碎30个可以打碎的东西。
- tchinese: **打碎它們** — 在洞穴裡打碎30個可以打碎的東西。
- brazilian: **Quebra-quebra** — Quebre 30 coisas nas tocas.
- french: **Casse-tout** — Casse 30 choses dans les terriers.
- spanish: **Rompelotodo** — Rompe 30 cosas en las madrigueras.
- latam: **Rompelotodo** — Rompe 30 cosas en las madrigueras.
- german: **Scherbenhaufen** — Zerbrich 30 Dinge in den Bauen.
- russian: **Вдребезги** — Разбей 30 вещей в норах.
- polish: **Trzask-prask** — Rozbij 30 rzeczy w norach.

### `ACH_FALLS`
- koreana: **쓰러져도** — 10번 쓰러지고 다시 일어난다.
- english: **Even If I Fall** — Fall 10 times and get back up.
- japanese: **倒れても** — 10回倒れて、また立ちあがる。
- schinese: **就算倒下** — 倒下10次，又站起来。
- tchinese: **就算倒下** — 倒下10次，又站起來。
- brazilian: **Mesmo caindo** — Caia 10 vezes e levante de novo.
- french: **Même si je tombe** — Tombe 10 fois et relève-toi.
- spanish: **Aunque caiga** — Cae 10 veces y vuelve a levantarte.
- latam: **Aunque caiga** — Cae 10 veces y vuelve a levantarte.
- german: **Auch wenn ich falle** — Fall 10-mal hin und steh wieder auf.
- russian: **Даже если упаду** — Упади и поднимись 10 раз.
- polish: **Nawet jeśli upadnę** — Upadnij i wstań 10 razy.

### `ACH_BESTIARY`
- koreana: **낯익은 얼굴들** — 도감에 이웃 10종을 적는다.
- english: **Familiar Faces** — Note 10 kinds of neighbors in the bestiary.
- japanese: **見なれた顔** — ずかんに近所を10種書く。
- schinese: **认识的邻居** — 在图鉴里记下10种邻居。
- tchinese: **認識的鄰居** — 在圖鑑裡記下10種鄰居。
- brazilian: **Rostos conhecidos** — Anote 10 tipos de vizinhos no bestiário.
- french: **Visages familiers** — Note 10 sortes de voisins dans le bestiaire.
- spanish: **Caras conocidas** — Anota 10 tipos de vecinos en el bestiario.
- latam: **Caras conocidas** — Anota 10 tipos de vecinos en el bestiario.
- german: **Bekannte Gesichter** — Trag 10 Arten von Nachbarn ins Tierbuch ein.
- russian: **Знакомые лица** — Запиши в бестиарий 10 видов соседей.
- polish: **Znajome twarze** — Zapisz w bestiariuszu 10 rodzajów sąsiadów.

### `ACH_TALENTS`
- koreana: **자라는 재주** — 재주 넷을 깨운다.
- english: **Growing Skills** — Awaken four skills.
- japanese: **育つわざ** — わざを4つ起こす。
- schinese: **成长的本领** — 唤醒四项本领。
- tchinese: **成長的本領** — 喚醒四項本領。
- brazilian: **Habilidades crescendo** — Desperte quatro habilidades.
- french: **Talents en herbe** — Éveille quatre talents.
- spanish: **Habilidades que crecen** — Despierta cuatro habilidades.
- latam: **Habilidades que crecen** — Despierta cuatro habilidades.
- german: **Wachsende Talente** — Erwecke vier Talente.
- russian: **Умения растут** — Пробуди четыре умения.
- polish: **Zdolności rosną** — Obudź cztery zdolności.

### `ACH_DREAM_RUSH`
- koreana: **끝나지 않는 실** — 넷을 이어서 꾸는 꿈을 끝까지 깬다.
- english: **Endless Thread** — Clear the dream of all four in a row.
- japanese: **終わらない糸** — 四つをつづけて見る夢を最後までやりとげる。
- schinese: **不断的丝** — 把连续四场的梦做到最后。
- tchinese: **不斷的絲** — 把連續四場的夢做到最後。
- brazilian: **Fio sem fim** — Complete o sonho dos quatro seguidos.
- french: **Fil sans fin** — Termine le rêve des quatre d'affilée.
- spanish: **Hilo sin fin** — Supera el sueño de los cuatro seguidos.
- latam: **Hilo sin fin** — Supera el sueño de los cuatro seguidos.
- german: **Endloser Faden** — Schaffe den Traum aller vier am Stück.
- russian: **Бесконечная нить** — Пройди сон всех четырёх подряд.
- polish: **Nić bez końca** — Przejdź sen całej czwórki pod rząd.

### `ACH_VILLAGE_DECOR`
- koreana: **북적이는 마을** — 포포의 꾸미기 6개를 다 산다.
- english: **Bustling Village** — Buy all 6 of Popo's decorations.
- japanese: **にぎやかな村** — ポポのかざり6つをぜんぶ買う。
- schinese: **欢乐的村子** — 买下波波的全部6件装饰。
- tchinese: **歡樂的村子** — 買下波波的全部6件裝飾。
- brazilian: **Vila animada** — Compre os 6 enfeites do Popo.
- french: **Village animé** — Achète les 6 décorations de Popo.
- spanish: **Aldea animada** — Compra los 6 adornos de Popo.
- latam: **Aldea animada** — Compra los 6 adornos de Popo.
- german: **Lebhaftes Dorf** — Kauf alle 6 Dekos von Popo.
- russian: **Живая деревня** — Купи у Попо все 6 украшений.
- polish: **Gwarna wioska** — Kup wszystkie 6 ozdób Popo.

### `ACH_FIRST_KNOT`
- koreana: **첫 매듭** — 실뜨기 1단계로 가장 깊은 곳에 닿는다.
- english: **First Knot** — Reach the deepest place on Cat's Cradle level 1.
- japanese: **はじめての結び目** — あやとり1段で、いちばん深いところに着く。
- schinese: **第一个结** — 在翻花绳第1级到达最深处。
- tchinese: **第一個結** — 在翻花繩第1級到達最深處。
- brazilian: **Primeiro nó** — Chegue ao lugar mais fundo na Cama de gato nível 1.
- french: **Premier nœud** — Atteins le Tréfonds au niveau 1 du jeu de ficelle.
- spanish: **Primer nudo** — Llega a lo más profundo en el nivel 1 de Cuna de gato.
- latam: **Primer nudo** — Llega a lo más profundo en el nivel 1 de Cuna de gato.
- german: **Erster Knoten** — Erreiche den tiefsten Grund auf Stufe 1 des Fadenspiels.
- russian: **Первый узелок** — Дойди до самой глуби на 1-м уровне верёвочек.
- polish: **Pierwszy supełek** — Dotrzyj do najgłębszego miejsca na 1. poziomie kociej kołyski.

### `ACH_ROOT_DOOR`
- koreana: **뿌리 문 너머** — 큰 나무 뒤의 뿌리 문을 지나 들판에 선다.
- english: **Past the Root Door** — Go through the root door behind the great tree and stand in the fields.
- japanese: **根の扉のむこう** — 大きな木のうしろの根の扉をぬけて、野原に立つ。
- schinese: **根门之外** — 穿过大树后面的根门，站到原野上。
- tchinese: **根門之外** — 穿過大樹後面的根門，站到原野上。
- brazilian: **Além da porta de raiz** — Passe pela porta de raiz atrás da Grande Árvore e pise nos campos.
- french: **Après la porte** — Passe la porte des racines derrière le Grand Arbre, vers les champs.
- spanish: **Tras la puerta** — Cruza la puerta de raíces detrás del gran árbol y pisa los campos.
- latam: **Tras la puerta** — Cruza la puerta de raíces detrás del gran árbol y pisa los campos.
- german: **Hinter der Wurzeltür** — Geh durch die Wurzeltür hinter dem Großen Baum und betritt die Felder.
- russian: **За корневой дверью** — Пройди через корневую дверь за Великим Древом и выйди в поля.
- polish: **Za korzenne drzwi** — Przejdź przez korzenne drzwi za Wielkim Drzewem i stań na polach.

### `ACH_HILL_HOME`
- koreana: **원정대 귀환** — 길 잃은 무리를 찾아 길머리로 돌아온다.
- english: **The Expedition Returns** — Find the lost flock and come back to the trailhead.
- japanese: **遠征隊帰還** — 迷子の群れを見つけて、道の口にもどる。
- schinese: **远征队归来** — 找到迷路的一群，回到路口。
- tchinese: **遠征隊歸來** — 找到迷路的一群，回到路口。
- brazilian: **A expedição volta** — Encontre o bando perdido e volte ao início da trilha.
- french: **Retour de l'expédition** — Retrouve la troupe égarée et reviens au départ du sentier.
- spanish: **Vuelve la expedición** — Encuentra a la manada perdida y vuelve al inicio del sendero.
- latam: **Vuelve la expedición** — Encuentra a la manada perdida y vuelve al inicio del sendero.
- german: **Expedition zurück** — Finde die verirrte Schar und kehr zum Wegbeginn zurück.
- russian: **Возвращение** — Найди заблудившуюся стайку и вернись к началу тропы.
- polish: **Powrót wyprawy** — Odnajdź zagubione stadko i wróć na początek szlaku.

### `ACH_FIGHT_TOGETHER`
- koreana: **맞잡은 손** — 모모와 처음으로 함께 친다.
- english: **Hand in Hand** — Strike together with Momo for the first time.
- japanese: **つないだ手** — はじめてモモといっしょに打つ。
- schinese: **牵着的手** — 第一次和茉茉一起出手。
- tchinese: **牽著的手** — 第一次和茉茉一起出手。
- brazilian: **De mãos dadas** — Ataque junto com a Momo pela primeira vez.
- french: **Main dans la main** — Frappe ensemble avec Momo pour la première fois.
- spanish: **Mano con mano** — Ataca junto a Momo por primera vez.
- latam: **Mano con mano** — Ataca junto a Momo por primera vez.
- german: **Hand in Hand** — Schlag zum ersten Mal gemeinsam mit Momo zu.
- russian: **Рука об руку** — Впервые ударь вместе с Момо.
- polish: **Ramię w ramię** — Pierwszy raz uderz razem z Momo.

### `ACH_CREEK_BACK`
- koreana: **돌아온 개울** — 물가 숲의 물을 막은 둑을 찾아가 마른 개울에 물을 돌려준다.
- english: **The Creek Comes Back** — Find the dam in Waterside Wood and give the dry creek its water.
- japanese: **もどってきた小川** — 水辺の森の堤をさがし、かれた小川に水を返す。
- schinese: **回来的小河** — 找到挡住水边森林河水的堤坝，把水还给干了的小河。
- tchinese: **回來的小河** — 找到擋住水邊森林河水的堤壩，把水還給乾了的小河。
- brazilian: **O riacho que voltou** — Ache a represa do Bosque da Beira-d'Água e devolva a água ao riacho.
- french: **Le ruisseau revenu** — Trouve le barrage du Bois du bord de l'eau et rends l'eau au ruisseau.
- spanish: **El arroyo que volvió** — Halla la presa del Bosque Ribereño y devuelve el agua al arroyo.
- latam: **El arroyo que volvió** — Halla la presa del Bosque Ribereño y devuelve el agua al arroyo.
- german: **Der Bach ist zurück** — Finde den Damm im Uferwald und gib dem trockenen Bach sein Wasser.
- russian: **Ручей вернулся** — Найди плотину в Прибрежном лесу и верни воду ручью.
- polish: **Strumień wrócił** — Znajdź tamę w Nadwodnym Lesie i oddaj wodę strumieniowi.

### `ACH_CANOPY_LIFT`
- koreana: **다시 오르는 바구니** — 윗마을과 아랫마을을 잇는 새 승강대를 세운다.
- english: **Going Up Again** — Build a new lift that joins the upper village and the lower.
- japanese: **また上がるかご** — 上の村と下の村をつなぐ新しい昇降台を立てる。
- schinese: **重新上升的吊篮** — 搭起连接上村和下村的新升降台。
- tchinese: **重新上升的吊籃** — 搭起連接上村和下村的新升降台。
- brazilian: **O cesto sobe de novo** — Construa um elevador novo que una a vila de cima e a de baixo.
- french: **Le panier remonte** — Bâtis un nouvel ascenseur entre le village d'en haut et celui d'en bas.
- spanish: **La cesta vuelve a subir** — Construye un elevador nuevo que una la aldea de arriba y la de abajo.
- latam: **La cesta vuelve a subir** — Construye un elevador nuevo que una la aldea de arriba y la de abajo.
- german: **Der Korb fährt wieder** — Bau einen neuen Aufzug, der das obere und das untere Dorf verbindet.
- russian: **Снова вверх** — Построй подъёмник между верхней и нижней деревнями.
- polish: **Kosz znów jedzie w górę** — Zbuduj nową windę, która połączy górną wioskę z dolną.

### `ACH_GARDEN_OAK`
- koreana: **건네받은 자리** — 정원 참나무 곁에서, 오래 자리를 지킨 이의 이야기를 듣는다.
- english: **A Place Handed On** — By the garden's oak, hear out the one who has long kept its places.
- japanese: **受けついだ場所** — 庭のカシの木のそばで、種番の話を聞く。
- schinese: **接过来的位置** — 在庭园的橡树旁，听完那位久守此处者的话。
- tchinese: **接過來的位置** — 在庭園的橡樹旁，聽完那位久守此處者的話。
- brazilian: **Lugar passado** — Junto ao carvalho do jardim, ouça o guardião das sementes.
- french: **Une place transmise** — Près du chêne du jardin, écoute le gardien des graines.
- spanish: **Un lugar heredado** — Junto al roble del jardín, escucha al guardián de semillas.
- latam: **Un lugar heredado** — Junto al roble del jardín, escucha al guardián de semillas.
- german: **Ein übergebener Platz** — Hör an der Eiche im Garten dem Samenhüter zu.
- russian: **Переданное место** — У дуба в саду выслушай того, кто так долго хранил эти места.
- polish: **Przekazane miejsce** — Przy dębie w ogrodzie wysłuchaj strażnika nasion.

### `ACH_GARDEN_SURVEY`
- koreana: **꼬리표대로** — 돌담 어귀에 엉킨 풀 일곱을 꼬리표 자리에 갈라 꽂는다.
- english: **By Their Tags** — Sort the seven tangled plants by the stone wall into their tagged spots.
- japanese: **札のとおりに** — 石垣のそばの草七つを、札のとおりに分けてさす。
- schinese: **照着木牌** — 把石墙入口处缠在一起的七棵草，分别插到木牌的位置。
- tchinese: **照著木牌** — 把石牆入口處纏在一起的七棵草，分別插到木牌的位置。
- brazilian: **Pelas etiquetas** — Separe as sete plantas junto ao muro pelas etiquetas.
- french: **Selon les étiquettes** — Trie les sept plantes emmêlées près du mur, chacune à son étiquette.
- spanish: **Según las etiquetas** — Separa las siete plantas enredadas junto al muro, cada una en su etiqueta.
- latam: **Según las etiquetas** — Separa las siete plantas enredadas junto al muro, cada una en su etiqueta.
- german: **Nach den Schildern** — Sortier die sieben Pflanzen an der Mauer nach Schildern.
- russian: **По биркам** — Разбери семь трав у стены по местам с бирками.
- polish: **Według zawieszek** — Rozdziel siedem splątanych roślin przy murze według zawieszek.

### `ACH_WIND_BRIDGE`
- koreana: **바람 속 다리** — 바람 고개를 지나 줄다리 맞은편 끝에 선다.
- english: **A Bridge in the Wind** — Cross the windy pass and stand at the far end of the rope bridge.
- japanese: **風の中の橋** — 風の峠をこえて、つり橋の向こうの端に立つ。
- schinese: **风中的桥** — 越过风口，站到绳桥的另一头。
- tchinese: **風中的橋** — 越過風口，站到繩橋的另一頭。
- brazilian: **Uma ponte no vento** — Atravesse o passo do vento e chegue à outra ponta da ponte de cordas.
- french: **Un pont dans le vent** — Franchis le col du vent et gagne l'autre bout du pont de cordes.
- spanish: **Un puente en el viento** — Cruza el paso del viento y llega al otro extremo del puente de cuerdas.
- latam: **Un puente en el viento** — Cruza el paso del viento y llega al otro extremo del puente de cuerdas.
- german: **Eine Brücke im Wind** — Überquer den Windpass und stell dich ans andere Ende der Seilbrücke.
- russian: **Мост на ветру** — Пройди перевал ветров и верёвочный мост до конца.
- polish: **Most na wietrze** — Przejdź przez przełęcz wiatru i stań na drugim końcu mostu z lin.

### `ACH_FIELD_ENDING`
- koreana: **이제 어디로** — 바람 너머까지 다녀와서 포포의 물음에 답한다.
- english: **Where To Next** — Make it all the way Beyond the Wind and back, and answer Popo's question.
- japanese: **これから、どこへ** — 風の向こうまで行って帰り、ポポの問いに答える。
- schinese: **接下来去哪儿** — 一路走到风的彼方再回来，回答波波的问题。
- tchinese: **接下來去哪裡** — 一路走到風的彼方再回來，回答波波的問題。
- brazilian: **E agora, pra onde?** — Vá até Além do Vento, volte e responda à pergunta do Popo.
- french: **Et maintenant, où ?** — Pousse jusqu'à Par-delà le vent, reviens, et réponds à la question de Popo.
- spanish: **¿Y ahora adónde?** — Llega hasta Más Allá del Viento, vuelve y responde a la pregunta de Popo.
- latam: **¿Y ahora adónde?** — Llega hasta Más Allá del Viento, vuelve y responde a la pregunta de Popo.
- german: **Und wohin jetzt?** — Geh bis Jenseits des Windes und zurück und beantworte Popos Frage.
- russian: **А теперь куда?** — Дойди до места «За ветром», вернись и ответь на вопрос Попо.
- polish: **No to dokąd teraz?** — Dojdź do miejsca Za Wiatrem i wróć, a potem odpowiedz na pytanie Popo.

### `ACH_NEW_PATHS`
- koreana: **다시 걷는 길** — 다녀온 뒤에 난 새 길 넷을 걸어 본다.
- english: **Walking It Again** — Walk the four new paths made since your trip.
- japanese: **もう一度歩く道** — 帰ってきてからできた、新しい道四つを歩いてみる。
- schinese: **再走一遍** — 走一走回来以后才有的四条新路。
- tchinese: **再走一遍** — 走一走回來以後才有的四條新路。
- brazilian: **Andar de novo** — Ande pelos quatro caminhos novos que surgiram depois da viagem.
- french: **Marcher de nouveau** — Parcours les quatre nouveaux chemins apparus après le voyage.
- spanish: **Volver a andar** — Recorre los cuatro caminos nuevos que surgieron tras el viaje.
- latam: **Volver a andar** — Recorre los cuatro caminos nuevos que surgieron tras el viaje.
- german: **Noch einmal gehen** — Geh die vier neuen Wege, die seit deiner Reise entstanden sind.
- russian: **Пройтись ещё раз** — Пройди по четырём новым путям после похода.
- polish: **Jeszcze raz pieszo** — Przejdź czterema nowymi drogami, które powstały po wyprawie.
