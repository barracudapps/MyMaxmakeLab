<sub>[← Générateurs](07-generateurs.md) · [Sommaire](README.md) · [Sécurité →](09-securite.md)</sub>

# 8. Machines et connexion

![Étape Machine (laser)](images/machine-laser.png)

## Se connecter

- **USB** : choisissez le port et la vitesse (115200 par défaut).
- **Wi-Fi** : adresse et port (telnet 23 pour GRBL Wi-Fi, ESP3D, FluidNC et
  la HiMill ; 2222 pour la Carvera).
- **Protocole** : *GRBL* (comptage de caractères, le plus rapide) ou
  *Smoothieware / Carvera* (chaque ligne attend son acquittement). Ce
  second mode convient aussi aux relais Wi-Fi qui supportent mal les
  lignes envoyées en rafale, comme celui de la HiMill (ESP3D) : il est
  choisi tout seul pour une machine détectée derrière ESP3D, ou pour le
  profil HiMill en Wi-Fi.

## Détecter les machines

**Détecter les machines** interroge les ports USB à plusieurs vitesses et
cherche sur le réseau local, puis reconnaît le firmware : GRBL, grblHAL,
FluidNC, Smoothieware, Makera Carvera, Marlin. Un clic remplit la connexion
et le protocole.

```mermaid
flowchart LR
    B["Détecter"] --> U["USB : $I, ?, version, M115<br/>à 115200, 250000, 57600, 9600"]
    B --> N["Réseau local : ports 23 et 2222"]
    B --> M["Annonces mDNS"]
    B --> C["Balise UDP Carvera"]
    U & N & M & C --> L["Liste : firmware · adresse · version"]
```

> Ouvrir un port USB redémarre la plupart des cartes Arduino : décochez
> *USB aussi* si une autre machine en USB travaille (imprimante 3D en cours
> d'impression).

## Profils de machine

*Machine › Réglages de la machine* : nom, laser ou CNC, taille du plateau,
course Z, coin d'origine, valeur S de pleine puissance (`$30`), mode laser
(`M4`), hauteur de sécurité, scripts de début et de fin, **changeur
d'outils**, **plateau 5 axes**, **diamètre de l'écrou de pince** et
**capteur d'outil** (voir [Sécurité](09-securite.md)).

Le script de fin s'exécute en tout dernier, après le retour de l'outil
(broche et arrosage déjà coupés), juste avant `M2`.

À la connexion, la taille du plateau et la course Z prennent les valeurs
du contrôleur (`$130` à `$132`) : la grille correspond à l'espace de travail
réel. Option *Prendre la course du contrôleur* pour le désactiver.

### Maxmake HiMill D1S

Profil prêt dans le menu **Machine** : 280 × 200 × 80 mm, broche à 13 000
(`$30`), origine à l'**arrière gauche** du plateau : la broche est à gauche
et le plateau mobile tout avancé vers vous, donc l'outil au-dessus de
l'arrière du plateau. Comme MaxmakeLAB, chaque programme est encadré par
`[STREAM_START]` et `[STREAM_END]`, commandes du firmware HiMill (qui se
présente sous le nom GCARVIN) ; une reprise de travail les réémet.

### Laser et broche sur la même machine (HiMill)

Le module laser n'est pas sur l'axe de la broche. *Décalage du laser* (dans
les réglages d'une CNC dont le mode laser est activé) indique où tombe le
point laser par rapport à la broche ; les calques laser sont déplacés
d'autant, si bien qu'une gravure et un fraisage du même dessin tombent au
même endroit. Pour le mesurer : gravez un point au laser, amenez la pointe
d'une fraise exactement dessus, et entrez la différence de position.

Le firmware de la HiMill pilote la broche avec `M3` tant qu'il n'est pas
passé en laser : cocher *Mode laser* ne suffit pas. Comme MaxmakeLAB,
l'application envoie `[LASER_MODE:1]` avant un cadrage allumé ou un
calque laser, et `[LASER_MODE:0]` avant un calque de fraisage ou quand
vous faites tourner la broche à la main. Après un changement de tête,
la bascule attend que vous ayez repris et que la machine soit arrêtée.

### HiMill en Wi-Fi : ligne par ligne ou carte SD

Le Wi-Fi de la HiMill passe par un relais ESP3D. Les lignes envoyées en
rafale y arrivaient coupées et la machine les refusait (`error:1`) : en
Wi-Fi, l'application envoie donc chaque ligne après la réponse de la
précédente. C'est sûr, mais plus lent : la tête marque un petit arrêt à
chaque ligne, et une gravure d'image peut durer deux fois l'estimation.
Comme la HiMill garde `$32=0`, le laser ne baisse pas pendant ces arrêts
et brûle plus profond : réduisez un peu la puissance des découpes.

**Par la carte SD de la machine (essai)** : cette case, dans le panneau
Travail, envoie le travail sur la carte SD de la HiMill par le Wi-Fi
(FTP, comme MaxmakeLAB), puis prévient la machine qu'il est prêt
(`[SD_FILE_READY:mml.nc]`). La machine lit alors le fichier elle-même,
à vitesse régulière. L'avancement s'affiche dans le cadre de la machine
(« Carte SD : … »), avec **Annuler le fichier** ; pendant ce temps les
déplacements manuels restent verrouillés et **Arrêter** fonctionne. Un
travail avec changement de tête ne peut pas partir de la carte SD.

> Cette fonction n'a pas encore été vérifiée sur la machine : selon le
> firmware, la HiMill peut démarrer aussitôt ou attendre un appui sur son
> bouton. Faites le premier essai à très faible puissance.

## Déplacer la tête

La carte **Déplacer la tête** de l'étape Machine a un pavé de flèches, Z+
et Z−. Un clic ou un appui bref avance d'un pas ; maintenu plus de 0,3 s,
la tête avance jusqu'au relâchement.

**Précision** : Micro (0,01 mm), Fin (0,1), Normal (1), Rapide (10), Très
rapide (50). Le niveau règle le pas et la vitesse quand on maintient : en
Micro et Fin la tête avance lentement et s'arrête pile.

| Clavier | Action |
|---|---|
| `←` `→` `↑` `↓` | X et Y (deux flèches : diagonale) |
| `Page ↑` / `Page ↓` | Z |
| `1` … `5` | niveau de précision |
| `+` / `−` | niveau plus grossier / plus fin |
| `⇧` / `⌥` maintenus | un niveau plus grossier / plus fin le temps de l'appui |

Relâcher une touche arrête toujours la tête, même si l'on change d'onglet
entre-temps.

Après un homing réussi, les déplacements s'arrêtent aux bouts de course :
l'application connaît alors l'espace machine (position de homing, sens de
homing `$23`, course `$130` à `$132`). Avant le homing, un déplacement est
seulement limité à une course d'axe.

Avec le placement **Sur le plateau** (onglet Machine, encadré Travail),
une fois le homing fait, l'application place le zéro de travail X/Y au
coin avant gauche de la course : le dessin est découpé là où il apparaît
sur le plateau, et la croix de la tête montre sa vraie place. Les
boutons Zéro X, Zéro Y et « Zéro XY ici » sont alors grisés ; pour poser
le dessin ailleurs, choisissez « La position de la tête marque… ». Le
zéro Z reste libre. Sans homing, le point (0,0) du dessin va au zéro de
travail, comme sur toute machine GRBL.

Avec **La position de la tête marque…**, le travail part de la tête : le
point choisi du dessin (centre, coin ou point cliqué) est sous la tête au
démarrage. Cochez **Z aussi** pour que la hauteur actuelle de la tête
soit le Z0 : descendez la fraise sur le dessus du matériau, ou la tête
laser à sa hauteur de mise au point, puis démarrez. Le travail est alors
entièrement relatif à la tête, en X, Y et Z, sans toucher aux zéros
enregistrés dans le contrôleur.

Le sens de homing de chaque axe vient de `$23`, corrigé par les positions
où la tête a été vue depuis le homing : la HiMill en mode laser annonce
un `$23` qui ne correspond pas à ses coordonnées.

Rappel : **Y+ va vers l'arrière** ;
pour ramener la tête (ou l'outil, sur un plateau mobile) vers vous, c'est
la flèche du bas (Y−).

**Broche** (fraiseuse) : *Faire tourner* démarre la broche à la vitesse
choisie et attend 3 s qu'elle soit lancée. Faites tourner la fraise avant
d'approcher la matière : au contact elle coupe un peu au lieu de casser.
Cela permet aussi d'usiner à la main avec les flèches. Tant que la broche
tourne, les déplacements sont limités à 1000 mm/min (300 mm/min en
descente). Un travail, un arrêt ou un arrêt d'urgence reprennent la main
sur la broche.

## Réglages du contrôleur et mode avancé

Le **mode avancé** (préférences) affiche la console, les macros et
l'éditeur des réglages `$$` avec leurs explications. Seul ce mode permet
de lever les verrous de démarrage ; la surveillance en direct reste active.

![Préférences](images/preferences.png)

## Makera Carvera

Découverte Wi-Fi, changeur d'outils (`M6 T…`), raisons d'arrêt expliquées
(échec du changeur, capot ouvert, broche trop chaude…), outil en broche
affiché.

## Mise à jour du firmware

En mode avancé, *Machine › Firmware* flashe GRBL sur Arduino (`avrdude`) ou
grblHAL / FluidNC sur ESP32 (`esptool`), avec confirmation des risques et
journal en direct. Le firmware constructeur de la HiMill n'est pas pris en
charge (protocole non public).

![Mise à jour du firmware](images/firmware.png)

---

<sub>[← Générateurs](07-generateurs.md) · [Sommaire](README.md) · [Sécurité →](09-securite.md)</sub>
