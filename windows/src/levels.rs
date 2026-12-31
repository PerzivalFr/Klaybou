const M: i64 = 1_000_000;
const G: i64 = 1000 * M;

pub const ALL: [(&str, i64, &str); 30] = [
    ("Petite pousse", 0, "sprout"), ("Équilibriste", M, "balance"), ("Bien réveillé", 10 * M, "coffee"), ("Lancé", 50 * M, "jog"), ("À fond dedans", 100 * M, "desk"), ("En surchauffe", 500 * M, "blaze"),
    ("Gros biscoteaux", G, "strong"), ("Gros appétit", 2500 * M, "piggy"), ("Grand patron", 5 * G, "limo"), ("Grand luxe", 10 * G, "yacht"), ("Bain d'or", 15 * G, "vault"), ("Roi des tokens", 25 * G, "throne"),
    ("Pharaon", 35 * G, "pharaoh"), ("Dragon", 50 * G, "dragon"), ("Force de la nature", 100 * G, "volcano"), ("Monument historique", 200 * G, "monument"), ("En orbite", 400 * G, "rocket"), ("Légende galactique", 600 * G, "cosmos"),
    ("Zen absolu", 800 * G, "zen"), ("Maître de l'univers", 1000 * G, "blackhole"), ("Voyageur du temps", 1500 * G, "hourglass"), ("Roi des abysses", 2000 * G, "abyss"), ("Savant fou", 3000 * G, "lab"), ("Colosse", 4000 * G, "colossus"),
    ("Maître des tempêtes", 5000 * G, "storm"), ("Phénix", 6000 * G, "phoenix"), ("Cœur de diamant", 7000 * G, "diamond"), ("Gardien des portails", 8000 * G, "portal"), ("Créateur de mondes", 9000 * G, "worlds"), ("Dieu des tokens", 10000 * G, "temple"),
];

pub const SEARCHING: &str = "search";

pub fn of(tokens: i64) -> usize { ALL.iter().rposition(|l| tokens >= l.1).unwrap_or(0) }

pub fn has(clip: &str) -> bool { clip == SEARCHING || ALL.iter().any(|l| l.2 == clip) }
