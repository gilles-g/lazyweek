# lazyweek — spécifications

Réécriture en TUI Rust de `planning-native` (Tauri), extraite de son code au commit `cda55dc`.

Le but : voir, semaine par semaine, le travail git d'un contributeur sur tous les dépôts de son espace de travail : une grille dépôts × semaines, puis le détail d'une semaine jusqu'au commit.

Les règles des sections 2 et 3 sont celles de l'original, sauf R23 et les libellés, passés en anglais. Les écarts volontaires sont en section 6, les décisions prises en section 9.

---

## 1. Vocabulaire

| Terme | Sens |
|---|---|
| **Espace de travail** | la racine sous laquelle les dépôts sont cherchés |
| **Dépôt** | un dépôt git, nommé par son chemin relatif à la racine : `gitlab/planning` |
| **Contributeur** | la personne dont on mesure l'activité, reconnue par son email |
| **Période** | les N dernières semaines ISO, semaine courante comprise |
| **Chantier** | les commits qui parlent de la même chose dans un dépôt |
| **Nature du travail** | Feature, Fix, Maintenance, Refactoring, Documentation, Tests, Other |
| **Activité** | le travail déjà fait : celle du contributeur sur une période, d'une semaine, d'une journée, ou d'un dépôt (ses chantiers) |
| **Intensité** | le palier de couleur d'une case, relatif à la case la plus chargée |

---

## 2. Règles métier

### Semaine et dates

- **R1** — Une semaine ISO va du lundi au dimanche et se représente par son lundi. Identifiant `2026-W31`, libellé court `W31`, libellé long `Mon 27 Jul → Sun 02 Aug`.
- **R2** — Un identifiant sans semaine réelle est refusé : `2025-W53`, `2026-W00`, `semaine prochaine`. `2026-W53` existe.
- **R3** — Une journée s'écrit `Mon 27 Jul` : jour et mois en anglais sur trois lettres, numéro sur deux chiffres, quelle que soit la langue du système.

### Commit

- **R4** — Le jour, la semaine et l'heure d'un commit se lisent dans **son propre fuseau** (date d'auteur), sans conversion. Un commit de 23 h 30 UTC reste au jour UTC.
- **R5** — Empreinte affichée sur 7 caractères, heure en `HH:MM`.
- **R6** — Un message conventionnel suit `^(?<prefix>[a-zA-Z]+)(?:\((?<scope>[^)]+)\))?!?:\s*(?<description>.+)$`. Le scope passe en minuscules. Un message libre est sa propre description.
- **R7** — La nature vient du préfixe, sans tenir compte de la casse :

| Préfixes | Nature |
|---|---|
| `feat` `feature` `gestion` | Feature |
| `fix` `hotfix` `bugfix` `correctif` | Fix |
| `chore` `ci` `build` `deps` `config` `release` | Maintenance |
| `refactor` `perf` `style` | Refactoring |
| `doc` `docs` | Documentation |
| `test` `tests` | Tests |
| tout le reste, ou aucun préfixe | Other |

### Chantier

- **R8** — Clé de regroupement, dans cet ordre :
  1. la première référence de ticket du sujet (`\b[A-Z]{2,10}-\d{1,6}\b`) ;
  2. `scope:description` en minuscules ;
  3. la description en minuscules.
- **R9** — Libellé : la description du commit le plus récent, sans la référence, débarrassée aux deux bouts des séparateurs (espace, tabulation, `-`, `–`, `—`, `:`, `·`, `|`), première lettre en capitale, accents compris. S'il ne reste rien : `Untitled`.
- **R10** — Nature d'un chantier : la plus fréquente parmi ses commits ; à égalité, la première rencontrée.
- **R11** — La référence ne s'affiche que si le chantier est lié à un ticket.

### Regroupements et ordres

- **R12** — Dépôts d'une semaine ou d'une journée, et chantiers d'un dépôt : du plus de commits au moins. À égalité, l'ordre de première apparition tranche (tri stable, jamais de `HashMap`).
- **R13** — Commits d'un dépôt : du plus récent au plus ancien.
- **R14** — Une semaine a toujours sept journées, même vides.

### Grille

- **R15** — Lignes : les dépôts ayant au moins un commit sur la période, par total décroissant.
- **R16** — Colonnes : toutes les semaines de la période, même vides, de la plus récente à la plus ancienne. La semaine courante est la première, collée aux noms de dépôts : c'est elle que l'œil doit lire d'abord.
- **R17** — Intensité d'une case de `n` commits, `max` étant la case la plus chargée de la grille :

| Condition | Palier |
|---|---|
| `n = 0` | nul |
| `3n ≤ max` | faible |
| `3n ≤ 2max` | moyen |
| sinon | fort |

- **R18** — Le total par semaine occupe une ligne : la première à l'écran (`All repos`, voir I11), la dernière en sortie texte (`Total`). Un zéro ne s'écrit pas, ni dans une case ni dans un total.
- **R19** — Profondeurs proposées : 4, 8, 12, 26, 52 semaines. Maximum 52.
- **R20** — On ne va pas au-delà de la semaine courante. On peut remonter plus loin que la dernière colonne de la grille.

---

## 3. Lecture des dépôts

- **R21** — Un dépôt est un dossier contenant `.git`, à trois niveaux au plus sous la racine.
- **R22** — Le parcours ne descend jamais dans `vendor`, `node_modules`, `var`, `.idea`, ni dans les noms de `excluded_directories`. La comparaison porte sur le nom exact, à toute profondeur. La racine est toujours explorée, même si son nom est exclu.
- **R23** — Seuls comptent les dépôts où le contributeur a au moins un commit sur la période. Ils sont lus du dernier commit le plus récent au plus ancien, toutes branches et tous auteurs confondus ; à égalité, ordre alphabétique des chemins. Tous sont montrés.
- **R24** — Le journal couvre toutes les branches, sans les merges.
- **R25** — La borne basse passée à git porte une heure et un fuseau explicites : sur une date nue, git applique l'heure courante et perd des commits du lundi.
- **R26** — Une ligne ou une date illisible écarte ce commit seulement. Un dépôt où git échoue compte pour vide. L'UTF-8 invalide est remplacé.

Commandes, corrections de la section 6 comprises :

```bash
git log --exclude=refs/stash --all -1 --format=%ct

git log --exclude=refs/stash --all --no-merges -i --fixed-strings \
    --author='<jane@example.com>' \
    --since=2026-07-25T00:00:00+02:00 \
    --format='%H%x1f%aI%x1f%s'
```

---

## 4. Configuration

`~/.config/lazyweek/config.toml` sous Linux, ou le chemin donné par `LAZYWEEK_CONFIG`. Ce fichier n'est pas partagé avec l'application native.

| Clé | Défaut | Rôle |
|---|---|---|
| `workspace` | `~/workspace` à la création | racine explorée (chemin absolu) |
| `contributor` | `git config user.email` à la création | email du contributeur |
| `week_count` | 12 | profondeur au démarrage |
| `excluded_directories` | `[]` | s'ajoute aux exclusions fixes, ne les remplace pas |

Le fichier est créé au premier lancement avec les valeurs déduites.

---

## 5. Interface

### Ligne de commande

```
lazyweek [--weeks N] [--week 2026-W31]
```

`--weeks` va de 1 à 52 ; `--week` ouvre sur cette semaine. Ils remplacent `?weeks=` et `/semaine/{week}`. S'y ajoutent `--help` et `--version`.

Quand la sortie n'est pas un terminal (`lazyweek | less`), le programme écrit la grille puis le détail de la semaine demandée, en texte sans couleur ni coupure, et se termine.

### Écran

Grille en haut (la moitié de la hauteur au plus), détail dessous ; chaque panneau défile seul. Exemple sur le jeu de référence de `tests/common/mod.rs`, à quatre semaines :

```
 lazyweek · jane@example.com · /home/jane/workspace                     4 weeks 
┌ Grid ────────────────────────────────────────────────────────────────────────┐
│             W31 W30 W29 W28                                                  │
│ All repos     4   1                                                          │
│ boutique      3   1                                                          │
│ vitrine       1                                                              │
└──────────────────────────────────────────────────────────────────────────────┘
┌ W31 · Mon 27 Jul → Sun 02 Aug · 4 commits · 2 repos ─────────────────────────┐
│   Mon 27 Jul  no commits                                                     │
│   Tue 28 Jul  1                                                              │
│     ▸ vitrine  1                                                             │
│         Refonte page contact                                     Other     1 │
│   Wed 29 Jul  1                                                              │
│     ▸ boutique  1                                                            │
│         Fix                                                      Other     1 │
│   Thu 30 Jul  1                                                              │
│     ▾ boutique  1                                                            │
│         SHOP-1715 Recherche doublon prospect                   Feature     1 │
│           0123456  09:00  feat(panier): recherche doublon prospect - SHOP-17…│
│ ● Fri 31 Jul  1                                                              │
│     ▸ boutique  1                                                            │
│         SHOP-1715 Recherche doublon prospect                   Feature     1 │
│   Sat 01 Aug  no commits                                                     │
│   Sun 02 Aug  no commits                                                     │
└──────────────────────────────────────────────────────────────────────────────┘
 ← newer  → older  ↑↓ repo  Enter open  +/- range  r refresh             ? help 
```

- **I1** — Colonnes de 4 caractères. La colonne des noms reste fixe quand les semaines défilent. Au démarrage, la semaine courante est visible et ouverte, sauf si `--week` en demande une autre. Quand des dépôts ou des semaines ne tiennent pas, le bord bas le dit : `6 of 12 repos`, `8 of 52 weeks`.
- **I2** — Un nom de dépôt trop long se coupe **à gauche** (`…illes-g/dev-gourou`) : c'est la fin qui distingue deux dépôts d'une même organisation.
- **I3** — La semaine ouverte est marquée dans l'en-tête de la grille, pas sur toute la colonne.
- **I4** — Le jour courant porte `●` et une couleur. Une journée vide tient sur une ligne.
- **I5** — Singulier pour 1 seulement : `1 commit`, `2 commits`, `0 repos`.
- **I6** — Les commits sont repliés par défaut.
- **I7** — Couleurs prises dans la palette du terminal : bleu, bleu inversé, magenta inversé. Un palier n'impose jamais texte et fond ensemble : blanc sur bleu est illisible avec les thèmes pastel. Avec `NO_COLOR`, les paliers restent distincts par les attributs (atténué, normal, gras, inversé).

- **I11** — La ligne choisie dans la grille filtre le détail aussitôt, d'une semaine à l'autre : `All repos`, choisie au départ et toujours visible, montre tout ; un dépôt ne montre que lui, et son nom remplace le nombre de dépôts dans le titre. Le choix suit le dépôt, pas sa ligne, quand une relecture réordonne la grille ; si le dépôt en disparaît, tout est montré.

### Touches

| Touche | Effet |
|---|---|
| `←` `→` ou `h` `l` | semaine plus récente / plus ancienne, comme à l'écran, dans les deux panneaux |
| `↑` `↓` ou `k` `j` | grille : dépôt montré dans le détail (I11) ; détail : dépôt d'une journée |
| `PgUp` `PgDn` | défiler le détail |
| `Tab` | changer de panneau |
| `Enter` | grille : passer au détail ; détail : déplier ou replier les commits |
| `Esc` | revenir à la grille, puis à tous les dépôts ; fermer l'aide |
| `t` | revenir à la semaine courante |
| `+` `-` | profondeur suivante / précédente |
| `r` | actualiser |
| `?` | aide |
| `q` `Ctrl+C` | quitter |

### États

| État | Affichage |
|---|---|
| Première lecture | `Reading repos…`, l'interface répond déjà à `q` |
| Relecture | les données précédentes restent, avec un témoin dans l'en-tête |
| Aucune activité | `No activity in this period.` à la place de la grille |
| Terminal sous 60 × 15 | un message demande d'agrandir |

- **I8** — La lecture ne bloque jamais l'affichage. Si plusieurs lectures se chevauchent, seule la dernière demandée s'affiche.
- **I9** — Le terminal est restauré à la sortie, sur erreur et sur panique.
- **I10** — Aucun caractère de contrôle issu d'un commit n'atteint le terminal. C'est l'équivalent du test d'échappement HTML de l'original.

---

## 6. Écarts volontaires avec l'original

### Défauts à ne pas reproduire

« Prouvé » : rejoué sur un dépôt jetable avec git 2.53. « Lu » : constaté dans le code, non rejoué.

| # | Défaut | Preuve | Correction |
|---|---|---|---|
| **E1** | Un `git stash` compte comme un commit (`index on main: …`), car `--all` inclut `refs/stash` | Prouvé | `--exclude=refs/stash` avant `--all` |
| **E2** | L'email est abaissé en minuscules, puis comparé par git en respectant la casse et comme une regex : `Jane@Example.com` disparaît, `jane@exampleXcom` est compté | Prouvé | `-i --fixed-strings` et l'email entre chevrons |
| **E3** | Un contributeur vide compte les commits de tout le monde | Prouvé | refus au démarrage |
| **E4** | Un commit du lundi 00:30 +09:00 échappe à la borne calculée à Paris | Prouvé | borne reculée de 2 jours, la période filtre le surplus |
| **E5** | Un worktree rangé sous la racine compte ses commits une seconde fois | `.git` fichier : prouvé ; parcours : lu | ignorer les `.git` qui sont des fichiers |
| **E6** | « Actualiser » met à jour le détail et le total, pas les cases de la grille | Lu | tout relire |
| **E7** | `week_count = 0` rend toutes les pages en erreur ; au-delà de 52, la valeur passe | Lu | refus hors de 1 à 52 |
| **E8** | Une configuration illisible est remplacée en silence par des valeurs déduites | Lu | message avec le chemin du fichier, code de sortie non nul |
| **E9** | Une racine inexistante, ou écrite avec `~`, donne une grille vide sans explication | Lu | même traitement que E8 |
| **E10** | `depot_limit` s'applique avant de savoir où le contributeur a travaillé : sur un espace réel, 0 commit perdu à 12 semaines, 10 sur 910 à 26, 147 sur 1900 à 52 | Mesuré | aucune limite (R23) |

Conséquence de E5 : les sous-modules, qui ont eux aussi un `.git` fichier, ne sont plus comptés à part.

Limite conservée : le motif de ticket reconnaît aussi `UTF-8` ou `SHA-256`.

### Ce qui disparaît

- Serveur HTTP, Turbo, Stimulus, Vite, Tauri, WebKitGTK et templates.
- Icône de barre des tâches : elle évitait une relecture à la réouverture.
- Bascule clair / sombre : le terminal a déjà son thème.
- Cache des journaux et son délai d'une minute : l'activité lue reste en mémoire et `r` relit tout. Une lecture complète a pris 0,37 s sur 79 dépôts et 52 semaines, disque chaud.
- Barre de progression simulée, non commitée dans l'original.

### Hors périmètre

Souris, écriture dans les dépôts, plusieurs contributeurs, export, Windows.

---

## 7. Architecture

`ratatui` 0.30, qui fournit `crossterm`, et Rust ≥ 1.88. Pas de `tokio` : un fil pour les touches, un pour la lecture, un canal `mpsc` vers la boucle d'affichage.

```
src/domain/           règles R1 à R20
src/git/              lecture des dépôts, R21 à R26
src/config.rs         fichier de configuration et ses refus
src/main.rs           choix entre TUI et sortie texte
src/arguments.rs      --weeks, --week
src/command.rs        une touche → une commande
src/app.rs            navigation : une commande donne un nouvel état
src/readings.rs       ce que l'écran attend, ce qu'il a reçu, ce qui est périmé
src/detail_cursor.rs  dépôt sélectionné et défilement du détail
src/reader.rs         lit l'activité d'une période selon la configuration
src/event_loop.rs     fils d'exécution, terminal
src/ui/               grille, détail, aide
src/report.rs         sortie texte
src/labels.rs         libellés communs à l'écran et à la sortie texte
```

`app.rs` et `readings.rs` ne connaissent ni le terminal ni git : la navigation se teste sans écran.

Le projet est autonome : `src/domain/` et `src/git/` sont une copie allégée du crate `core` de l'original, sans son cache, sans `depot_limit` et sans ce qui ne servait qu'à l'interface web. `src/domain/` ne connaît pas git, il l'atteint par le trait `Depots`.

---

## 8. Recette

`tests/domain/` et `tests/git/` couvrent R1 à R26, repris de l'original. S'y ajoutent :

| Test | Couvre |
|---|---|
| Un stash n'ajoute aucun commit | E1 |
| Un email signé avec des majuscules est reconnu, un email voisin ne l'est pas | E2 |
| Contributeur vide, `week_count` à 0 ou 53, TOML invalide, racine absente : refus avec message | E3, E7, E8, E9 |
| Un commit du lundi 00:30 +09:00 figure dans sa semaine | E4 |
| Un worktree sous la racine ne double pas les commits | E5 |
| Après `r`, un nouveau commit change la case, le total et le détail | E6 |
| Rendu de l'écran de la section 5, en instantané `TestBackend` + `insta` | I1 à I6 |
| `←` sur la semaine courante ne fait rien ; `→` après la dernière colonne ouvre une semaine plus ancienne | R20 |
| `↓` ne montre que le dépôt choisi ; il le reste après une relecture qui réordonne la grille | I11 |
| Sortie redirigée : grille et détail en texte, aucune séquence d'échappement | section 5 |
| Une lecture périmée qui arrive en dernier est ignorée | I8 |
| Un sujet contenant une séquence d'échappement s'affiche sans elle | I10 |
| `make smoke` : le binaire, piloté dans `tmux`, s'ouvre, déplie, relit, navigue et rend le terminal | bout en bout |

Parité contrôlée une fois, le 22 décembre 2026, sur un espace réel à 12 semaines : 425 commits contre 426 pour l'original au commit `cda55dc`, l'écart étant un stash (E1). Ordre des dépôts et totaux par semaine identiques à ceux de l'application native corrigée.

---

## 9. Décisions

Prises le 22 décembre 2026.

| Sujet | Décision | Raison |
|---|---|---|
| Nom | `lazyweek`, et « activité » dans le domaine au lieu de « planning » | un planning annonce ce qui est prévu, l'outil montre ce qui a été fait |
| Langue | interface, messages, README et `make help` en anglais ; code métier et specs en français | l'outil est destiné à être partagé, comme `lazylog` |
| Domaine | copié ici, aucune dépendance envers `planning-native` | le TUI se clone, se compile et se distribue seul ; en contrepartie, une correction du domaine se reporte à la main dans l'autre projet |
| Sens des semaines | la plus récente à gauche, comme l'original | la semaine courante se lit en premier ; les flèches suivent l'écran, donc `→` remonte le temps |
| Sélection dans la grille | filtre le détail en direct | déplacer une surbrillance sans effet ne servait à rien ; on suit maintenant un dépôt semaine après semaine |
| `depot_limit` | n'existe pas ici | la grille défile : la limite ne ferait que masquer des commits |
| Sortie texte | oui, quand la sortie n'est pas un terminal | se relit, se compare et se teste sans terminal |
