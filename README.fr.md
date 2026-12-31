<p align="center"><img src="docs/fr/banner.webp" alt="Klaybou et ses amis Bip, Caramel, Filou, Bouh, Banjo et Mochi : tes sessions de code avec l'IA, sans quitter ton jeu" width="100%"></p>

<p align="center">
Un petit overlay qui montre où en sont Claude Code, Codex, Gemini et Vibe pendant que tu joues ou que tu fais autre chose.<br>
Tu vois qui travaille, qui a fini et qui a besoin de toi, et tu réponds à la voix ou par écrit.
</p>

<p align="center">
<b>Windows · macOS · Linux</b><br>
<a href="https://klaybou.wh-web.fr/"><b>Site web</b></a> · <a href="#installation">Installation</a> · <a href="#ce-que-tu-peux-faire">Ce que tu peux faire</a> · <a href="#à-ton-goût">À ton goût</a> · <a href="#ce-qui-marche-et-où">Ce qui marche, et où</a> · <a href="#vie-privée">Vie privée</a> · <a href="README.md">English</a>
</p>

<p align="center">
<a href="https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou.exe"><b>Télécharger pour Windows</b></a> ·
<a href="https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-macos-arm64.zip"><b>Mac (puce Apple)</b></a> ·
<a href="https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-macos-x64.zip"><b>Mac (Intel)</b></a> ·
<a href="https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-linux-x64.tar.gz"><b>Linux</b></a> ·
<a href="https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-linux-arm64.tar.gz"><b>Linux (ARM)</b></a>
</p>

<p align="center"><img src="docs/fr/demo.webp" alt="Une tâche se termine, une autre session pose une question, tu lui réponds, tu l'appelles, puis tu regardes la liste" width="100%"></p>

> Fait par un utilisateur de Claude Code qui voulait suivre ses sessions sans quitter son jeu. Projet indépendant : il n'est ni créé, ni approuvé, ni pris en charge par Anthropic, OpenAI, Google ou Mistral AI. Les noms de produits appartiennent à leurs propriétaires.

**Klaybou a été réécrit pour la 1.5, sous Windows, macOS et Linux.** Les images viennent de Windows. macOS et Linux ont la même interface, sans les appels ni les messages pour l'instant : voir [ce qui marche, et où](#ce-qui-marche-et-où).

## Avec quels assistants

| Sous Windows | Claude Code | Codex | Gemini | Vibe |
|---|---|---|---|---|
| Qui travaille, qui a fini | Oui | Oui | Oui | Quand il a fini |
| Te dit qu'il a besoin de toi | Oui | Oui | Non | Oui |
| Autoriser ou refuser une demande | Oui | Oui, une fois le hook de Klaybou approuvé dans Codex | Non | Dans Vibe |
| Choisir la réponse à une question | Oui | Dans Codex | Non | Dans Vibe |
| Messages écrits et appels vocaux | Oui | Oui | Non | Non |
| Tokens | Oui | Oui | Non | Non |
| Limite d'utilisation | 5 heures et semaine | 5 heures et semaine | Non | Mois |

Chacun peut être coupé dans les réglages. Klaybou ne lit jamais tes discussions Gemini, seulement si l'app est en train de répondre.

## Ce que tu peux faire

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fr/ask.webp" alt="Une question de Claude avec ses trois propositions"><br><b>Répondre en un clic</b><br>La question s'ouvre par-dessus ton jeu avec ses propositions. Clique, coches-en plusieurs, ou passe : la suivante arrive.</td>
<td width="50%" valign="top"><img src="docs/fr/list.webp" alt="La liste des sessions, Claude Code et Codex côte à côte"><br><b>Voir toutes tes sessions</b><br>Clique sur la barre : qui travaille, depuis quand, sur quel assistant, et où en est ta limite.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fr/call.webp" alt="Un appel vocal avec une session"><br><b>Répondre à la voix</b><br>Appelle n'importe quelle session. Dis « c'est bon », ou ne parle plus pendant 30 secondes, et ça raccroche.</td>
<td width="50%" valign="top"><img src="docs/fr/write.webp" alt="Un message en train d'être écrit à une session"><br><b>Ou par écrit</b><br>Envoie un message depuis l'overlay et lis la réponse au même endroit.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fr/permit.webp" alt="Une demande d'autorisation avec la commande en entier"><br><b>Autoriser ou refuser</b><br>Tu lis la commande en entier avant de répondre. Klaybou ne décide jamais à ta place.</td>
<td width="50%" valign="top"><img src="docs/fr/change.webp" alt="Une modification de fichier, avec les lignes ajoutées et supprimées"><br><b>Vérifier une modification</b><br>Les lignes ajoutées en vert, les supprimées en rouge. Si une demande ne peut pas être montrée en entier, Klaybou propose plutôt d'ouvrir la session.</td>
</tr>
</table>

Pas envie d'être dérangé ? La cloche de la barre coupe les cartes et les sonneries. La mascotte reste, et le compteur aussi.

### Voir le résultat sans changer de fenêtre

Demande une image du résultat ou le code, et ça s'ouvre sur place. Dis « l'image est bonne » pour la fermer et continuer à parler.

<p align="center"><img src="docs/fr/picture.webp" alt="Une image partagée par Claude pendant un appel" width="100%"></p>

| Pendant un appel, dis | Ce qui se passe |
|---|---|
| « Tu en es où ? » | Il te raconte ce qui est fait et ce qu'il reste |
| « Montre-moi une image du résultat » | Elle s'ouvre en grand dans Klaybou |
| « Montre-moi le code » | Tu le lis sans quitter ton jeu |
| « Vas-y, envoie » | Il le fait : pendant un appel, tu peux tout demander |
| « L'image est bonne » | Ferme l'image, et l'appel continue |
| « C'est bon » | Raccroche |
| Rien pendant 30 secondes | Ça raccroche tout seul, après 10 secondes de compte à rebours |

## Vois venir tes limites

Où en sont tes 5 heures et ta semaine, et quand ça repart, pour chaque assistant qui le dit. Klaybou te prévient à 80 % et à 95 %, puis quand tu es bloqué, puis quand tu peux reprendre. Tu choisis les alertes que tu veux, assistant par assistant.

<p align="center"><img src="docs/fr/limits.webp" alt="Les limites d'utilisation de Claude Code, Codex et Vibe" width="90%"></p>

## Compte tes tokens, monte de niveau

Une seule fenêtre pour aujourd'hui, les 7 derniers jours, les 30 derniers ou depuis le début, par session ou par modèle, pour Claude Code et Codex. Elle montre aussi ce que ça coûterait au prix public de l'API, en euros ou en dollars. Avec un abonnement, ce n'est pas ce que tu paies, et tu peux le masquer.

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fr/tokens.webp" alt="Les tokens par jour et par session"><br><b>L'usage</b></td>
<td width="50%" valign="top"><img src="docs/fr/trophies.webp" alt="Les trente trophées, dont six débloqués"><br><b>Trente trophées à débloquer</b></td>
</tr>
</table>

Plus tu l'utilises, plus il va loin. Voici dix des trente niveaux.

<p align="center"><img src="docs/fr/levels.webp" alt="Dix des trente niveaux, de la petite pousse au dieu des tokens" width="100%"></p>

### Partage ta semaine

Ta journée, ta semaine ou ton mois sur une carte, en image ou en GIF animé, prête à coller. Le nom de tes sessions n'y est pas.

<p align="center"><img src="docs/fr/stats.webp" alt="Carte animée : heures de travail, tokens, demandes, discussions, heure de pointe et plus longue tâche" width="46%"></p>

## À ton goût

### Choisis ta mascotte

Klaybou a six amis. Chacun travaille, fait coucou, parle, danse et dort à sa façon, et a ses propres accessoires. Installe-les depuis **Réglages > Extensions**.

<p align="center"><img src="docs/fr/cast.webp" alt="Klaybou, Bip, Caramel, Filou, Bouh, Banjo et Mochi, qui font coucou puis travaillent" width="100%"></p>

### Donne-lui un décor

Il y en a quinze, au même endroit.

<p align="center"><img src="docs/fr/backdrops.webp" alt="Les quinze décors, de la plage à l'espace" width="90%"></p>

### Habille-le

25 couleurs ou la tienne, 17 tenues complètes, et 59 accessoires à combiner rien que pour Klaybou. Pas envie de choisir ? Lance le dé.

<p align="center"><img src="docs/looks.webp" alt="Douze Klaybou avec des couleurs et des accessoires différents" width="100%"></p>

<details>
<summary>Voir les 59 accessoires</summary>

<p align="center"><img src="docs/fr/shelf.webp" alt="Les 59 accessoires, rangés par tête, visage, corps, dos et main" width="100%"></p>

</details>

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fr/themes.webp" alt="Neuf thèmes tout prêts et les réglages de couleurs"><br><b>Les couleurs de l'interface</b><br>Neuf thèmes, ou tes couleurs, tes coins et ta transparence. Si un texte devenait illisible, Klaybou corrige.</td>
<td width="50%" valign="top"><img src="docs/fr/mascot.webp" alt="Réglages de la mascotte : couleur, pelage, tenues, nom et style"><br><b>Son look et son nom</b><br>En 3D animée, ou en dessin 2D léger qui laisse tout à ton jeu.</td>
</tr>
</table>

### Ou en liberté

Pose la mascotte où tu veux sur l'écran, ses cartes s'ouvrent à côté d'elle. Elle peut aussi se promener en bas de l'écran. Attrape-la et lance-la : elle rebondit.

<p align="center"><img src="docs/fr/free.webp" alt="La mascotte seule sur l'écran, avec une carte à côté d'elle" width="80%"></p>

Elle fait la sieste quand il ne se passe rien, danse s'il y a de la musique pendant qu'une session travaille, et fête chaque tâche finie.

<p align="center"><img src="docs/fr/moments.webp" alt="Klaybou qui travaille, dort, danse, soulève des haltères et plus encore" width="100%"></p>

### Tu as fait la tienne ?

Une extension, c'est un dossier d'images et un fichier `extension.json`, jamais un programme : Klaybou refuse tout le reste. Pour proposer la tienne au catalogue, [remplis ce formulaire](https://github.com/PerzivalFr/Klaybou/issues/new?template=extension.yml). Chaque fichier est d'abord vérifié à la main, et toutes ne sont pas retenues.

## Ce qui marche, et où

| | Windows | macOS | Linux |
|---|---|---|---|
| Sessions Claude Code, Codex et Vibe, tokens, niveaux et trophées | Oui | Oui | Oui |
| Mascottes, décors, thèmes, accessoires, carte des stats | Oui | Oui | Oui |
| Ouvrir une session dans Claude | Oui | Oui | Oui |
| Voir les questions et les demandes d'autorisation de Claude | Oui | Oui | Oui |
| Répondre à une question, autoriser ou refuser une demande | Oui | Pas encore | Avec [l'accessibilité](#linux) |
| Limites d'utilisation de Claude Code et de Codex | Oui | Oui | Oui |
| Gemini, et la limite de Vibe | Oui | Pas encore | Pas encore |
| Appels, messages, images et code partagés, demandes de Codex | Oui | Pas encore | Pas encore |
| Mise à jour depuis l'app | Oui | Ouvre la page | Ouvre la page |
| Raccourcis clavier | Oui | Pas encore | Sous KDE, pour la liste et la carte |
| Danser avec la musique | Oui | Spotify et Musique | Oui, navigateurs compris |

La version macOS et Linux passe ses tests automatiques sur de vraies machines, avec une vraie souris et un vrai clavier, sous macOS et sous KDE, Xfce et Openbox. GNOME n'a pas été essayé, et personne ne l'a encore utilisée au quotidien : les retours sont les bienvenus.

## Installation

### Windows

Il faut Windows 10 (1809 ou plus récent) ou Windows 11, et l'app de bureau de l'assistant que tu utilises.

1. Télécharge [Klaybou.exe](https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou.exe).
2. Ouvre-le et choisis quels assistants suivre, quand il doit se lancer, où l'installer et si tu veux la mascotte. Puis clique sur **Installer**. Pas besoin des droits d'administrateur. **Juste l'essayer** le lance sans rien installer.

<p align="center"><img src="docs/fr/install.webp" alt="La fenêtre d'installation : assistants à suivre, lancement, dossier et mascotte" width="70%"></p>

Le programme n'est pas signé : Windows peut afficher un avertissement la première fois.

### macOS 14 ou plus récent

1. Télécharge et décompresse [Klaybou-macos-arm64.zip](https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-macos-arm64.zip) (puce Apple) ou [Klaybou-macos-x64.zip](https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-macos-x64.zip) (Intel), et place `Klaybou.app` dans Applications.
2. L'app n'est pas validée par Apple, donc macOS la bloque la première fois. Va dans **Réglages Système > Confidentialité et sécurité**, puis choisis **Ouvrir quand même**.

### Linux

Télécharge [Klaybou-linux-x64.tar.gz](https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-linux-x64.tar.gz), ou [Klaybou-linux-arm64.tar.gz](https://github.com/PerzivalFr/klaybou/releases/latest/download/Klaybou-linux-arm64.tar.gz) pour ARM, puis :

```sh
tar xzf Klaybou-linux-x64.tar.gz
./klaybou/install.sh
```

Les fenêtres sont placées avec X11 : sous Wayland, il faut XWayland.

Pour répondre aux questions et aux demandes d'autorisation de Claude depuis Klaybou, quitte l'app Claude et lance-la avec l'accessibilité :

```sh
env ACCESSIBILITY_ENABLED=1 claude-desktop --force-renderer-accessibility
```

Klaybou presse alors les boutons à ta place, comme un lecteur d'écran. Il n'autorise ou ne refuse que sur une carte qui montre la commande que tu as lue. Avec l'accessibilité, les autres programmes de ta session peuvent aussi lire et presser les boutons de Claude.

### Mettre à jour

Tes réglages et ton Klaybou personnalisé sont gardés. Pas besoin de désinstaller l'ancienne version.

- **Windows, depuis la 1.4.4 ou avant** : ouvre le nouveau `Klaybou.exe` et accepte de remplacer l'ancien. À partir de la 1.5, un bouton le fait pour toi, dans la liste ou dans **Réglages > Général**.
- **macOS** : quitte Klaybou, puis remplace `Klaybou.app` dans Applications.
- **Linux** : relance `install.sh`, puis ouvre Klaybou.

Sous macOS et Linux, Klaybou te dit quand une nouvelle version est sortie et ouvre sa page.

### Désinstaller

Ouvre **Réglages > Général** et clique sur **Désinstaller**, tout en bas. Ça supprime le programme, tes réglages et les mascottes téléchargées. Celles que tu as faites toi-même restent dans le dossier des extensions.

## Bon à savoir

Sous Windows :

- **Il clique dans les apps Claude et Codex à ta place.** Il n'existe pas d'API publique pour ça : une mise à jour de ces apps peut casser les appels et les messages, le temps que Klaybou soit adapté.
- Un jeu en plein écran exclusif le cache. Utilise le mode fenêtré ou sans bordure.
- Si ton jeu tourne en administrateur, tes touches peuvent ne pas arriver jusqu'à Klaybou pendant que tu joues.

<details>
<summary>Les appels, les langues et les limites connues</summary>

- Si tu choisis un micro, Klaybou le règle aussi pour l'app que tu appelles, dans le mélangeur de volume de Windows. Reprends « Celui de Windows » pour l'annuler.
- Pendant un appel ou un envoi, la fenêtre de l'app est déplacée hors de l'écran, puis remise à sa place.
- L'interface suit la langue de ton ordinateur, ou celle que tu choisis : français, anglais, allemand, espagnol, italien, portugais, indonésien, hindi, japonais, coréen ou chinois. Les textes sont dans `lang` et `app/lang` : les corrections de personnes dont c'est la langue sont les bienvenues.
- « C'est bon » et « l'image est bonne » marchent dans ces onze langues. Klaybou les lit dans la transcription de l'appel. Quand l'assistant travaille, elle peut arriver en retard ; le français et l'anglais passent aussi par la reconnaissance vocale de Windows, immédiate. Dans tous les cas, l'appel se coupe après 30 secondes de silence.
- La limite de Codex est celle écrite après sa dernière réponse. Celle de Vibe est lue dans l'app Vibe, dont la fenêtre doit rester ouverte. Gemini n'affiche pas la sienne.
- Le coût en euros ou en dollars utilise des prix publics et un taux de change fixes, ceux de décembre 2026, pour que Klaybou n'ait pas à aller les chercher sur internet. Depuis le début, c'est une estimation.

Testé sur Windows 11, avec un seul écran à 100 % et l'app Claude en français. Les écrans multiples, les autres tailles d'affichage et les autres langues sont prévus dans le code, mais pas encore essayés sur une vraie machine. Les messages et les appels avec Codex ont moins servi que ceux avec Claude.

</details>

## Vie privée

Klaybou n'envoie tes sessions, tes messages et tes réglages à personne, et n'a ni compte ni statistiques. Voici tout ce qui passe par internet :

- **GitHub, pour les mises à jour** : une fois par jour, et quand tu cliques sur **Vérifier**, il demande si une nouvelle version est sortie. Tu peux couper la vérification du jour dans **Réglages > Général**.
- **GitHub, pour les extensions** : le catalogue quand tu ouvres la page Extensions, et celles que tu installes.
- **Ton usage de Claude**, si tu laisses **Montrer la limite** : Klaybou lance Claude Code, qui le demande à Anthropic avec ta propre connexion, comme sa commande `/usage`. Ça ne coûte aucun token. Klaybou ne voit jamais ton mot de passe ni ta connexion.

GitHub voit ton adresse IP, comme n'importe quel site. macOS et Linux font les trois mêmes choses.

Il lit les fichiers de session que ces outils gardent sur ton ordinateur (`~/.claude`, `~/.codex`, `~/.vibe`), y compris la transcription de tes appels vocaux, et demande à ton système si de la musique est en cours. Pendant un appel, sous Windows, sa reconnaissance vocale écoute en local les phrases ci-dessus.

Les réglages, le compte des tokens avec le titre de tes sessions, et un petit journal sont dans `%LOCALAPPDATA%\Klaybou` sous Windows, `~/Library/Application Support/Klaybou` sous macOS et `~/.config/klaybou` sous Linux. Le journal contient les heures et les étapes des appels, pas ce que tu dis ou écris.

## Compiler

<details>
<summary>Le compiler toi-même</summary>

Klaybou est écrit en [Rust](https://rustup.rs), dans `app`.

**Windows** : le script construit d'abord le petit hook pour Codex, puis Klaybou.

```powershell
powershell -ExecutionPolicy Bypass -File app\build.ps1
```

**macOS et Linux** : construis-le, puis fais le paquet avec Python 3. `.github/workflows/build.yml` montre les commandes exactes pour chaque système.

La mascotte est modelée et animée par `art/claude3d.py` et `art/scenes.py` (les niveaux de tokens) dans [Blender](https://www.blender.org) 5, et `art/pack.py` transforme les images en planches dans `art/sprites`. Les autres mascottes ont chacune leur script à côté. Tu n'en as besoin que pour modifier les personnages.

</details>

## Licence

[MIT](LICENSE) : utilise-le, modifie-le et partage-le librement, tant que tu gardes le texte de la licence. Il est fourni sans aucune garantie.

Les licences des bibliothèques utilisées sont dans [app/THIRD-PARTY-NOTICES.txt](app/THIRD-PARTY-NOTICES.txt) pour Windows, et dans le paquet pour macOS et Linux.
