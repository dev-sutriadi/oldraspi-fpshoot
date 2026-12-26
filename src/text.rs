//! Every sentence on screen, in Indonesian and English.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lang {
    Id,
    En,
}

impl Lang {
    pub fn from_env() -> Self {
        let value = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
            .unwrap_or_default();
        if value.starts_with("en") {
            Lang::En
        } else {
            Lang::Id
        }
    }

    pub fn pick(self, id: &'static str, en: &'static str) -> &'static str {
        match self {
            Lang::Id => id,
            Lang::En => en,
        }
    }
}

pub struct Briefing {
    pub name: (&'static str, &'static str),
    pub trains: (&'static str, &'static str),
    pub how: [(&'static str, &'static str); 3],
}

pub const BRIEFINGS: [Briefing; 5] = [
    Briefing {
        name: ("BIDIK", "AIM"),
        trains: ("ARAHKAN MOUSE DAN KLIK", "POINT THE MOUSE AND CLICK"),
        how: [
            (
                "TEMBAK 25 SASARAN SECEPATNYA.",
                "SHOOT 25 TARGETS AS FAST AS YOU CAN.",
            ),
            (
                "GESER MOUSE, LALU KLIK KIRI.",
                "MOVE THE MOUSE, THEN LEFT CLICK.",
            ),
            (
                "TENGAH SASARAN = NILAI LEBIH. R ISI PELURU.",
                "BULLSEYE SCORES MORE. R RELOADS.",
            ),
        ],
    },
    Briefing {
        name: ("JELAJAH", "MOVE"),
        trains: (
            "JALAN DENGAN WASD SAMBIL MELIHAT",
            "WALK WITH WASD WHILE LOOKING",
        ),
        how: [
            ("AMBIL 8 SUAR BERURUTAN.", "COLLECT THE 8 BEACONS IN ORDER."),
            (
                "W A S D JALAN, SHIFT LARI, MOUSE MENOLEH.",
                "W A S D WALK, SHIFT RUNS, MOUSE TURNS.",
            ),
            (
                "E MEMBUKA PINTU. IKUTI PANAH DI ATAS.",
                "E OPENS DOORS. FOLLOW THE ARROW.",
            ),
        ],
    },
    Briefing {
        name: ("LACAK", "TRACK"),
        trains: ("MENGIKUTI SASARAN BERGERAK", "FOLLOW A MOVING TARGET"),
        how: [
            ("KALAHKAN 8 MONSTER TERBANG.", "DEFEAT 8 FLYING MONSTERS."),
            (
                "TAHAN KLIK KIRI DAN IKUTI MONSTERNYA.",
                "HOLD LEFT CLICK AND FOLLOW THE MONSTER.",
            ),
            ("R MENGISI PELURU.", "R RELOADS."),
        ],
    },
    Briefing {
        name: ("TOMBOL", "KEYS"),
        trains: ("GANTI SENJATA DAN ISI PELURU", "SWITCH WEAPONS AND RELOAD"),
        how: [
            (
                "MONSTER MERAH: TEKAN 1. BIRU: TEKAN 2.",
                "RED MONSTER: PRESS 1. BLUE: PRESS 2.",
            ),
            (
                "SENJATA YANG SALAH TIDAK MELUKAI.",
                "THE WRONG WEAPON DOES NO DAMAGE.",
            ),
            (
                "R MENGISI PELURU. ADA 20 MONSTER.",
                "R RELOADS. THERE ARE 20 MONSTERS.",
            ),
        ],
    },
    Briefing {
        name: ("ARENA", "ARENA"),
        trains: ("SEMUA SEKALIGUS", "EVERYTHING AT ONCE"),
        how: [
            ("BERTAHAN SAMPAI 5 GELOMBANG.", "SURVIVE 5 WAVES."),
            (
                "A D HINDARI BOLA API. BIDIK KEPALANYA.",
                "A D DODGE FIREBALLS. AIM FOR THE HEAD.",
            ),
            (
                "1 2 SENJATA, R PELURU. AMBIL KOTAK HIJAU.",
                "1 2 WEAPON, R RELOAD. TAKE GREEN KITS.",
            ),
        ],
    },
];
