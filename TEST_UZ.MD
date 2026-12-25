# Test natijalari

Terminal Garden 0.1.0 (commit `200a581`), 2026-yil 26-dekabr.

**Qisqacha:** dastur RAMda taxminan 4 MB joy oladi, protsessorning bitta yadrosidan 2% dan kam foydalanadi va 67 ta avtomatik testning hammasidan o'tadi.

## Xotira va protsessor

| Ko'rsatkich | Oddiy oyna (80×24) | Katta oyna (200×55) |
|---|---|---|
| RAM (RSS) | 3,7 MB | 4,5 MB |
| Shundan faqat o'ziniki (PSS) | 0,9 MB | 1,7 MB |
| Protsessor (bitta yadrodan) | 0,53% | 1,87% |

- **RSS** dastur ishlatayotgan butun xotira, boshqa dasturlar bilan umumiy tizim kutubxonalari ham shu hisobda.
- **PSS** umumiy kutubxonalarni ulardan foydalanayotgan dasturlar orasida bo'lib hisoblaydi, shuning uchun u kichikroq.
- **Katta oyna** ko'proq resurs oladi, chunki unda chiziladigan belgilar 5 baravardan ko'p.

## Tezlik va hajm

| Ko'rsatkich | Natija |
|---|---|
| `terminal-garden status`, bog' hozirgina yopilgan | 1,5 ms |
| `terminal-garden status`, bog' 1 yil yopiq turgan | 1,4 ms |
| Ekran yangilanishi | sekundiga taxminan 10 marta |
| Dastur faylining hajmi | 1,2 MB |

- **Bir yillik tanaffus sezilmaydi.** Bog' o'tgan vaqtni soniyama-soniya emas, 3 soatlik bo'laklarda hisoblaydi. Bir yil 2920 ta bo'lak, xolos. Ikki natija orasidagi 0,1 ms farq o'lchov xatoligi.
- **Sekundiga 10 marta** yangilanish ataylab tanlangan: animatsiya uchun yetarli va batareyani tejaydi. Bu o'lchov natijasi emas, koddagi sozlama.

## Avtomatik testlar

| Modul | Testlar | Nimani tekshiradi |
|---|---|---|
| `ui` | 11 | ekran, kichik oynalar, yozuvlarning sig'ishi |
| `garden` | 9 | yopiq paytdagi o'sish, eski saqlash fayllari |
| `plant` | 8 | o'sish bosqichlari, chanqash, yomg'ir, fasllar |
| `app` | 7 | tugmalar, commit mukofotlari |
| `code` | 6 | git'dan o'qish, ketma-ket kunlar, kunlik chegara |
| `scenery` | 6 | osmon ranglari, quyosh va oy, yomg'ir va qor |
| `art` | 4 | har bir o'simlikning o'ziga xos ko'rinishi |
| `config` | 3 | sozlama fayli va undagi xatolar |
| `save` | 3 | saqlash, yuklash, buzilgan fayl |
| `weather` | 3 | fasllar va ob-havo |
| `color` | 2 | ranglar va mavzular |
| `main` | 2 | buyruq qatori parametrlari |
| `visitors` | 2 | kapalak, asalari va yaltiroq qo'ng'izlar |
| `sky` | 1 | kun vaqtlari |
| **Jami** | **67** | **hammasi o'tdi** |

| Tizim | Natija |
|---|---|
| Linux | o'tdi |
| Windows | o'tdi |
| macOS | o'tdi |

Uchala tizimdagi testlar GitHub Actions'da ishlagan. Windows va macOS'da oynaning o'zi hali qo'lda ochib ko'rilmagan.

## Qanday o'lchandi

- **Kompyuter:** Intel Core i7-12700H, Linux 7.3.6.
- **Dastur:** reliz versiyasi (`cargo install` bilan o'rnatilgan).
- **Bog':** 7 ta o'simlik, bahor, yomg'ir. Yomg'ir animatsiyasi doim harakatda bo'lgani uchun tanlangan.
- **Xotira va protsessor:** dastur `tmux` ichida ochilib, 30 soniya kuzatilgan. Ma'lumot `/proc` dan olingan.
- **Ishga tushish vaqti:** har bir holat 50 marta ishga tushirilib, o'rtadagi qiymat (mediana) olingan.

## Cheklovlar

- Terminalning o'zi ishlatadigan xotira va protsessor hisobga kirmagan.
- Sozlamalarda repolar ko'rsatilsa, har daqiqada `git` ham qisqa vaqt ishlaydi. U o'lchanmagan.
- Natijalar bitta kompyuterga tegishli, boshqasida farq qilishi mumkin.
- `cargo run` sinov versiyasini ochadi, u bu yerdagi natijalardan sekinroq ishlaydi.

## O'zingiz tekshirish uchun

```sh
cargo test --locked
```

Dastur ochiq turganda uning xotirasi va protsessorini ko'rish (Linux):

```sh
ps -o rss,pcpu,comm -C terminal-garden
```

`rss` kilobaytda ko'rsatiladi. `pcpu` dastur ochilganidan beri o'rtacha foizni bildiradi.
