using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;

namespace Klaybou
{
    // Prix publics de l'API Claude au 27 décembre 2026, en dollars par million de tokens : https://platform.claude.com/docs/en/about-claude/pricing
    public static class Prices
    {
        const double EurosPerDollar = 1 / 1.0695, HaikuLong = 5;
        const int HaikuLimit = 100000;

        class Price
        {
            public double Input, Cache, Output;
        }

        static readonly Dictionary<string, Price> table = new Dictionary<string, Price>
        {
            { "claude-fable-5-2", Of(8, 0.20, 40) }, { "claude-mythos-5-2", Of(8, 0.20, 40) }, { "claude-fable-5-1", Of(10, 0.25, 50) }, { "claude-mythos-5-1", Of(10, 0.25, 50) }, { "claude-fable-5", Of(10, 1, 50) }, { "claude-mythos-5", Of(10, 1, 50) },
            { "claude-opus-5-6", Of(4, 0.20, 20) }, { "claude-opus-5-5", Of(4, 0.20, 20) }, { "claude-opus-5", Of(5, 0.50, 25) }, { "claude-opus-4-8", Of(5, 0.50, 25) }, { "claude-opus-4-7", Of(5, 0.50, 25) }, { "claude-opus-4-6", Of(5, 0.50, 25) }, { "claude-opus-4-5", Of(5, 0.50, 25) }, { "claude-opus-4", Of(15, 1.50, 75) },
            { "claude-sonnet-5-6", Of(2, 0.10, 10) }, { "claude-sonnet-5-5", Of(2, 0.10, 10) }, { "claude-sonnet-5", Of(2, 0.20, 10) }, { "claude-sonnet-4", Of(3, 0.30, 15) },
            { "claude-haiku-5-5", Of(0.10, 0.01, 0.50) }, { "claude-haiku-4-5", Of(1, 0.10, 5) }
        };

        static readonly string[] longestFirst = table.Keys.OrderByDescending(k => k.Length).ToArray();

        static Price Of(double input, double cache, double output) { return new Price { Input = input, Cache = cache, Output = output }; }

        static string Find(string model)
        {
            var known = longestFirst.FirstOrDefault(k => model == k || model.StartsWith(k + "-", StringComparison.Ordinal));
            var family = model.Split('-');
            if (known != null || family.Length < 2) return known;
            return table.Keys.FirstOrDefault(k => k.StartsWith("claude-" + family[1] + "-", StringComparison.Ordinal));
        }

        public static double Dollars(string model, long input, long shortCache, long longCache, long cached, long written, bool fast, bool american)
        {
            var name = Find(model);
            if (name == null) return 0;
            var price = table[name];
            var sum = price.Input * (input + 1.25 * shortCache + 2 * longCache) + price.Cache * cached + price.Output * written;
            if (name == "claude-haiku-5-5" && input + shortCache + longCache + cached > HaikuLimit) sum *= HaikuLong;
            return sum * (fast ? 2 : 1) * (american ? 1.1 : 1) / 1e6;
        }

        public static string Currency
        {
            get { return Settings.Money != "" ? Settings.Money : new[] { "fr", "de", "es", "it" }.Contains(Say.Language) ? "EUR" : "USD"; }
        }

        public static bool Shown { get { return Currency != "none"; } }

        public static string Text(double dollars)
        {
            var euros = Currency == "EUR";
            var amount = euros ? dollars * EurosPerDollar : dollars;
            var format = (NumberFormatInfo)CultureInfo.GetCultureInfo(Say.Language == "en" ? "en-US" : Say.Culture.Name).NumberFormat.Clone();
            format.CurrencySymbol = euros ? "€" : "$";
            return "≈ " + amount.ToString(amount < 99.5 ? "C2" : "C0", format);
        }

        public static string Rate { get { return EurosPerDollar.ToString("0.00", Say.Culture); } }
    }
}
