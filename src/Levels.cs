using System;
using System.Linq;

namespace Klaybou
{
    public class Level
    {
        const long Million = 1000000, Billion = 1000 * Million;

        public string Name, Clip;
        public long From;

        public static readonly Level[] All =
        {
            new Level { Name = "Petite pousse", From = 0, Clip = "sprout" },
            new Level { Name = "Équilibriste", From = Million, Clip = "balance" },
            new Level { Name = "Bien réveillé", From = 10 * Million, Clip = "coffee" },
            new Level { Name = "Lancé", From = 50 * Million, Clip = "jog" },
            new Level { Name = "À fond dedans", From = 100 * Million, Clip = "desk" },
            new Level { Name = "En surchauffe", From = 500 * Million, Clip = "blaze" },
            new Level { Name = "Gros biscoteaux", From = Billion, Clip = "strong" },
            new Level { Name = "Gros appétit", From = 2500 * Million, Clip = "piggy" },
            new Level { Name = "Grand patron", From = 5 * Billion, Clip = "limo" },
            new Level { Name = "Grand luxe", From = 10 * Billion, Clip = "yacht" },
            new Level { Name = "Bain d'or", From = 15 * Billion, Clip = "vault" },
            new Level { Name = "Roi des tokens", From = 25 * Billion, Clip = "throne" },
            new Level { Name = "Pharaon", From = 35 * Billion, Clip = "pharaoh" },
            new Level { Name = "Dragon", From = 50 * Billion, Clip = "dragon" },
            new Level { Name = "Force de la nature", From = 100 * Billion, Clip = "volcano" },
            new Level { Name = "Monument historique", From = 200 * Billion, Clip = "monument" },
            new Level { Name = "En orbite", From = 400 * Billion, Clip = "rocket" },
            new Level { Name = "Légende galactique", From = 600 * Billion, Clip = "cosmos" },
            new Level { Name = "Zen absolu", From = 800 * Billion, Clip = "zen" },
            new Level { Name = "Maître de l'univers", From = 1000 * Billion, Clip = "blackhole" },
            new Level { Name = "Voyageur du temps", From = 1500 * Billion, Clip = "hourglass" },
            new Level { Name = "Roi des abysses", From = 2000 * Billion, Clip = "abyss" },
            new Level { Name = "Savant fou", From = 3000 * Billion, Clip = "lab" },
            new Level { Name = "Colosse", From = 4000 * Billion, Clip = "colossus" },
            new Level { Name = "Maître des tempêtes", From = 5000 * Billion, Clip = "storm" },
            new Level { Name = "Phénix", From = 6000 * Billion, Clip = "phoenix" },
            new Level { Name = "Cœur de diamant", From = 7000 * Billion, Clip = "diamond" },
            new Level { Name = "Gardien des portails", From = 8000 * Billion, Clip = "portal" },
            new Level { Name = "Créateur de mondes", From = 9000 * Billion, Clip = "worlds" },
            new Level { Name = "Dieu des tokens", From = 10000 * Billion, Clip = "temple" }
        };

        public static Level Of(long tokens) { return All.Last(l => tokens >= l.From); }

        public const string Searching = "search";

        public static bool Has(string clip) { return clip == Searching || All.Any(l => l.Clip == clip); }

        public int Rank { get { return Array.IndexOf(All, this) + 1; } }

        public Level Next { get { return Rank < All.Length ? All[Rank] : null; } }
    }
}
