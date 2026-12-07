<p align="center"><img src="docs/images/logo.png" width="96" alt="LogBeamLink"></p>

<h1 align="center">LogBeamLink</h1>

<p align="center"><b>Client pour le réseau EchoLink®, pour LogBeamOS et d'autres systèmes, Linux et Windows.</b></p>

<p align="center">
  <a href="https://github.com/octaviofilipepereira/LogBeamLink/releases"><img alt="Télécharger" src="https://img.shields.io/badge/t%C3%A9l%C3%A9charger-versions-2f81f7"></a>
  <img alt="Linux (.deb)" src="https://img.shields.io/badge/Linux-.deb-e95420">
  <img alt="Linux (.rpm)" src="https://img.shields.io/badge/Linux-.rpm-51a2da">
  <img alt="Arch Linux (PKGBUILD)" src="https://img.shields.io/badge/Arch_Linux-PKGBUILD-1793d1">
  <img alt="Windows (.exe)" src="https://img.shields.io/badge/Windows-.exe-0078d4">
  <a href="https://www.gnu.org/licenses/gpl-3.0.html"><img alt="Licence GPL v3" src="https://img.shields.io/badge/licence-GPL%20v3-blue"></a>
</p>

<p align="center"><a href="README.pt.md">Português</a> · <a href="README.md">English</a> · <a href="README.es.md">Español</a> · <b>Français</b></p>

---

LogBeamLink relie l'ordinateur au réseau EchoLink® avec le micro et le haut-parleur : relais, liaisons, conférences et autres stations du monde entier, à partir de la liste de l'annuaire. Il offre des favoris, des alarmes, les pays par continent et sur une carte, un agenda des nets et l'historique des contacts, que l'on peut exporter en ADIF pour tout logiciel de carnet de trafic. Il fait partie de [LogBeamOS](https://logbeam.org) et fonctionne sur d'autres systèmes Linux (paquets `.deb` et `.rpm`, et Arch Linux) et sur Windows 10 et 11.

> ✅ **LogBeamOS n'est pas nécessaire.** LogBeamLink s'installe sur tout système Linux 64 bits basé sur Ubuntu 24.04 ou Debian 13, ou une version plus récente, sur Fedora 44 et 45, sur openSUSE Tumbleweed, sur Arch Linux et sur Windows 10 et 11 64 bits : il suffit de télécharger le `.deb`, le `.rpm` ou l'installateur Windows depuis la [page des versions](https://github.com/octaviofilipepereira/LogBeamLink/releases) ; sur Arch Linux, il se compile avec le `PKGBUILD`. Voir [Installer](#installer).

> 🛠️ **En préparation :** la version arm64 (Raspberry Pi) et le paquet dans l'AUR.

**Sommaire :** [Fonctionnalités](#fonctionnalités) · [Captures d'écran](#captures-décran) · [Installer](#installer) · [Premiers pas](#premiers-pas) · [Confidentialité](#confidentialité) · [Compiler](#compiler) · [Crédits](#crédits) · [Contribuer](#contribuer-et-sécurité) · [Licence](#licence)

## Fonctionnalités

### Annuaire

| Fonctionnalité | Description |
|---|---|
| Liste des stations | Tous, relais, liaisons, conférences et utilisateurs, avec le drapeau du pays. Recherche par indicatif, lieu ou numéro de nœud. Un clic sur le titre d'une colonne trie la liste ; un autre, dans l'ordre inverse |
| Nouvelles | Les stations arrivées dans l'annuaire au cours de la dernière demi-heure |
| Favoris et alarmes | L'étoile marque un favori. La cloche active une alarme, qui prévient quand la station arrive, part, devient libre ou occupée |
| Pays et carte | Les pays par continent, avec les stations de chacun, et la carte du monde |
| Contactés | Les pays déjà contactés, tirés de l'historique, avec le nombre de connexions |

### Pendant le QSO

| Fonctionnalité | Description |
|---|---|
| Afficheur | Niveaux de réception et d'émission, perte et gigue de la réception, durée du QSO et temps d'émission |
| Pour émettre | Maintenir le bouton PTT ou la barre d'espace ; appuyer une fois pour commencer et une autre pour finir ; ou VOX. Chaque émission est limitée à 3 minutes |
| Sur la station | Qui est connecté à la station ou à la conférence ; un clic cherche l'indicatif dans la liste |
| Messages | Messages texte avec la station connectée |
| Son | Réduction du bruit (RNNoise) en réception, sans couper la voix des stations bruyantes, et sur le micro, le même volume pour les stations fortes et faibles, et graves et aigus du micro de −12 à +12 dB |
| Enregistrement | Le QSO enregistré dans un fichier WAV, dans le dossier Musique/LogBeamLink |
| Test audio | Se connecte à *ECHOTEST* (nœud 9999), qui renvoie ce que l'on a dit |

### Connexion et carnet

| Fonctionnalité | Description |
|---|---|
| Connexion directe ou par proxy | Directe, avec les ports UDP 5198 et 5199 ouverts sur le routeur, ou par proxy : le plus rapide de la liste publique, choisi automatiquement, ou un proxy au choix. Le proxy sert pour Starlink, l'internet mobile ou quand les ports ne peuvent pas être ouverts |
| Alerte des ports | Sans proxy, prévient quand le routeur change les ports, ce qui empêche certaines stations de répondre |
| Appels reçus | L'option « Accepter les appels quand la station est libre » décide si LogBeamLink répond aux appels. Les stations de la liste de refus (indicatifs ou codes de pays, comme PT, ES, FR) reçoivent la réponse « occupé » |
| Appel CQ | Le serveur EchoLink réunit deux stations qui lancent un appel CQ et qui s'acceptent l'une l'autre (langues, types de station et pays) ; LogBeamLink se connecte à la station qui répond. Les stations des derniers contacts et celles de la liste de refus sont écartées |
| Historique | Avec qui, quand (UTC) et pendant combien de temps ; double-clic pour se reconnecter. Export en ADIF pour tout logiciel de carnet de trafic |
| Agenda | Les nets à heure fixe (UTC), avec une alerte avant et au début |
| Quatre langues | Portugais, anglais, espagnol et français, selon la langue du système ; dans les autres langues, anglais |

## Captures d'écran

<table>
  <tr>
    <td align="center"><a href="docs/images/fr-lista.png"><img src="docs/images/fr-lista.png" width="380" alt="Liste des stations"></a><br><sub>Liste des stations</sub></td>
    <td align="center"><a href="docs/images/fr-ligado.png"><img src="docs/images/fr-ligado.png" width="380" alt="Connecté à un relais"></a><br><sub>Connecté à un relais</sub></td>
  </tr>
  <tr>
    <td align="center"><a href="docs/images/fr-paises.png"><img src="docs/images/fr-paises.png" width="380" alt="Pays par continent"></a><br><sub>Pays par continent</sub></td>
    <td align="center"><a href="docs/images/fr-mapa.png"><img src="docs/images/fr-mapa.png" width="380" alt="Carte"></a><br><sub>Carte</sub></td>
  </tr>
  <tr>
    <td align="center"><a href="docs/images/fr-agenda.png"><img src="docs/images/fr-agenda.png" width="380" alt="Agenda des nets"></a><br><sub>Agenda des nets</sub></td>
    <td align="center"><a href="docs/images/fr-definicoes-1.png"><img src="docs/images/fr-definicoes-1.png" width="380" alt="Paramètres, Connexion Internet"></a><br><sub>Paramètres → Connexion Internet</sub></td>
  </tr>
</table>

## Installer

| Système | État |
|---|---|
| LogBeamOS (fourni avec le système, depuis LogBeamOS Update 1.0.0-6) | ✅ Disponible |
| Ubuntu 24.04 ou plus récent, Debian 13 ou plus récent et autres distributions de même base, en amd64 (`.deb`) | ✅ Disponible |
| Windows 10 et 11 64 bits (installateur `.exe`) | ✅ Disponible |
| Fedora 44 et 45, openSUSE Tumbleweed, en x86_64 (`.rpm`) | ✅ Disponible |
| Arch Linux, en x86_64 (`PKGBUILD`) | ✅ Disponible |
| Arch Linux dans l'AUR | 🛠️ En préparation |
| Raspberry Pi et autres systèmes arm64 | 🛠️ En préparation |

### Ubuntu, Debian et autres systèmes Linux

- **Configuration requise :** système 64 bits (`amd64`) à paquets `.deb`, basé sur Ubuntu 24.04 ou Debian 13, ou une version plus récente. Testé sur LogBeamOS, sur un Ubuntu 24.04 vierge et sur un Debian 13 vierge.
- **Installation :** téléchargez le `.deb` depuis la [page des versions](https://github.com/octaviofilipepereira/LogBeamLink/releases) et installez-le avec `sudo apt install ./logbeamlink_X.Y.Z_amd64.deb`.
- **Vérifier le paquet :** `sha256sum logbeamlink_X.Y.Z_amd64.deb`. Le résultat doit être identique au SHA-256 publié sur la page de la version.
- **Désinstaller :** `sudo apt remove logbeamlink`. Les paramètres restent dans `~/.config/logbeamlink`, l'historique dans `~/.local/share/logbeamlink` et le journal d'activité dans `~/.local/state/logbeamlink`.

> ⚠️ Le dépôt apt de LogBeamOS est réservé à LogBeamOS : il contient des paquets propres au système, qui ne doivent pas être installés sur d'autres distributions. Sur les autres systèmes, installez le `.deb` de la page des versions.

### Fedora et openSUSE

- **Configuration requise :** Fedora 44 ou 45 ou openSUSE Tumbleweed, 64 bits (`x86_64`). Testé sur un Fedora 44 vierge, sur un Fedora 45 vierge et sur un openSUSE Tumbleweed vierge.
- **Installation :** téléchargez le `.rpm` depuis la [page des versions](https://github.com/octaviofilipepereira/LogBeamLink/releases) et installez-le avec `sudo dnf install ./logbeamlink-X.Y.Z-1.fc44.x86_64.rpm` sur Fedora, ou avec `sudo zypper install --allow-unsigned-rpm ./logbeamlink-X.Y.Z-1.fc44.x86_64.rpm` sur openSUSE (le paquet n'a pas de signature numérique).
- **Vérifier le paquet :** `sha256sum logbeamlink-X.Y.Z-1.fc44.x86_64.rpm`. Le résultat doit être identique au SHA-256 publié sur la page de la version.
- **Désinstaller :** `sudo dnf remove logbeamlink` ou `sudo zypper remove logbeamlink`. Les paramètres, l'historique et le journal d'activité restent dans les mêmes dossiers que sur Ubuntu.

### Arch Linux

- **Configuration requise :** Arch Linux (`x86_64`) avec `base-devel` et `git`. Testé sur un Arch Linux vierge.
- **Installation :** LogBeamLink est compilé sur l'ordinateur à partir du code de la version, avec le PKGBUILD du dépôt [logbeamlink-arch](https://github.com/octaviofilipepereira/logbeamlink-arch), de la même façon qu'un assistant AUR ; `makepkg` vérifie le SHA-256 du code avant de le compiler :
  ```
  git clone https://github.com/octaviofilipepereira/logbeamlink-arch.git
  cd logbeamlink-arch && makepkg -si
  ```
- **Mettre à jour :** dans le même dossier, `git pull && makepkg -si`.
- **Désinstaller :** `sudo pacman -R logbeamlink`. Les paramètres, l'historique et le journal d'activité restent dans les mêmes dossiers que sur Ubuntu.

Le paquet dans l'AUR arrivera plus tard ; logbeamlink-arch contient les mêmes fichiers que lui.

### Sur LogBeamOS

LogBeamLink est fourni avec LogBeamOS, depuis LogBeamOS Update 1.0.0-6 : il arrive et se met à jour par **Mettre à jour LogBeamOS**, comme les autres logiciels radio. Il fait partie du système : il n'est pas nécessaire de l'installer, et il ne faut pas le désinstaller.

### Windows

- **Configuration requise :** Windows 10 ou 11 64 bits. Aucun droit d'administrateur n'est nécessaire. Testé sur Windows 11 et sur Windows Server 2022.
- **Installation :** téléchargez `LogBeamLink-Setup-X.Y.Z.exe` depuis la [page des versions](https://github.com/octaviofilipepereira/LogBeamLink/releases) et ouvrez-le. Le programme s'installe dans `%LOCALAPPDATA%\Programs\LogBeamLink`, avec un raccourci dans le menu Démarrer.
- **Vérifier l'installateur :** dans PowerShell, `Get-FileHash LogBeamLink-Setup-X.Y.Z.exe`. Le résultat doit être identique au SHA-256 publié sur la page de la version (PowerShell l'affiche en majuscules).
- **Mettre à jour :** installez la nouvelle version par-dessus l'ancienne. Les paramètres et l'historique sont conservés.
- **Désinstaller :** dans les Paramètres de Windows, Applications → Applications installées → LogBeamLink → Désinstaller. Les paramètres et l'historique restent dans `%APPDATA%\logbeamlink` et le journal d'activité dans `%LOCALAPPDATA%\logbeamlink`.

> ⚠️ Le programme est gratuit et open source, et il est distribué **sans signature numérique** :
> - **SmartScreen :** Windows peut afficher « Windows a protégé votre ordinateur ». Pour continuer : « Informations complémentaires » → « Exécuter quand même ».
> - **Contrôle intelligent des applications (Windows 11) :** il peut bloquer l'installateur sans possibilité de continuer. Il faut alors le désactiver dans Sécurité Windows → Contrôle des applications et du navigateur → Contrôle intelligent des applications.

## Premiers pas

1. Il faut un indicatif validé sur le réseau EchoLink®, sur [echolink.org](https://www.echolink.org).
2. Au premier démarrage, les **Paramètres** s'ouvrent. Dans l'onglet **Station**, indiquez votre indicatif personnel (sans -L ni -R), votre mot de passe EchoLink, votre nom et votre lieu.
3. Dans l'onglet **Connexion Internet**, choisissez **Directe** si les ports UDP 5198 et 5199 sont ouverts sur le routeur ; sinon, ou avec Starlink ou l'internet mobile, choisissez **Proxy automatique**.
4. Double-cliquez sur une station de la liste, ou indiquez le numéro du nœud et appuyez sur **Connecter**. Pour parler, utilisez le bouton **PTT** ou la barre d'espace.

> 💡 Le **Test audio** se connecte à *ECHOTEST*, qui renvoie ce que l'on a dit : il sert à régler le micro avant le premier QSO.

## Confidentialité

- LogBeamLink se connecte uniquement aux serveurs EchoLink® (annuaire, liste publique des proxys et, pour le test du réseau et l'appel CQ, www.echolink.org), au proxy choisi et aux stations. À l'ouverture, il lit aussi le fichier de version sur logbeam.org : il n'envoie que le nom et la version du programme, et cela peut être désactivé dans Paramètres → Système. Il n'envoie aucune autre donnée à LogBeam ni à des tiers.
- Le test du réseau (à l'installation, à la première ouverture et dans Paramètres → Système) demande à www.echolink.org d'envoyer un paquet aux ports UDP 5198 et 5199. Le résultat reste sur l'ordinateur : `/var/lib/logbeamlink/teste-rede` ou `~/.local/state/logbeamlink/teste-rede` (sous Windows, `%LOCALAPPDATA%\logbeamlink\teste-rede`).
- L'appel CQ, seulement quand il est demandé, envoie à www.echolink.org, en HTTPS, l'indicatif et le mot de passe (en Base64, comme le programme officiel), le type de station, le pays et les choix de la fenêtre : langues, types de station et pays acceptés, et indicatifs refusés (les derniers contacts et ceux de la liste de refus).
- Le mot de passe EchoLink est conservé dans `~/.config/logbeamlink/config.toml` (sous Windows, dans `%APPDATA%\logbeamlink\config.toml`), lisible uniquement par l'utilisateur. Il part chiffré vers l'annuaire (RSA, comme dans le programme officiel), jamais en clair.
- Le journal d'activité (`~/.local/state/logbeamlink/activity.log` ; sous Windows, `%LOCALAPPDATA%\logbeamlink\activity.log`) reste sur l'ordinateur. Si vous le joignez à un rapport d'anomalie, retirez-en ce que vous ne voulez pas rendre public.

## Compiler

<details>
<summary>Instructions pour compiler LogBeamLink et son paquet</summary>

<br>

Configuration requise : un [Rust](https://rustup.rs) récent (testé avec la 1.97) et, sur Ubuntu ou une distribution de même base :

```
sudo apt install build-essential pkg-config libgtk-4-dev libasound2-dev libgsm1-dev
```

Compiler et tester :

```
cargo build --release
cargo test --release
```

Le test de bout en bout relie le moteur à une station simulée (`tests/peer.py`, en Python 3) sur un réseau privé, sans droits d'administrateur et sans toucher au réseau de l'ordinateur :

```
sh tests/run-peer-test.sh
```

Paquet `.deb`, avec la version de `Cargo.toml` (`1.0.0-rc1` dans `Cargo.toml` donne `1.0.0~rc1` dans le paquet) :

```
packaging/construir-deb.sh 1.3.0 dist
```

Paquet `.rpm` (Fedora, openSUSE) et paquet Arch Linux, à partir du code de la version : [packaging/rpm/logbeamlink.spec](packaging/rpm/logbeamlink.spec) (`rpmbuild -ba`) et [packaging/aur/PKGBUILD](packaging/aur/PKGBUILD) (`makepkg -si`). [.github/workflows/linux.yml](.github/workflows/linux.yml) compile les deux, les vérifie (`rpmlint`, `namcap`) et les teste sur des systèmes vierges.

Version Windows : elle se compile dans [MSYS2](https://www.msys2.org) (UCRT64). Les étapes, du programme à l'installateur, se trouvent dans [.github/workflows/windows.yml](.github/workflows/windows.yml) et dans [packaging/windows](packaging/windows).

</details>

## Crédits

- Le moteur réseau est né d'[echolink-tui](https://github.com/KI6UIT/echolink-tui), de Jeremy (KI6UIT), qui suit le protocole tel que l'implémente l'[echolib de SvxLink](https://github.com/sm0svx/svxlink/tree/master/src/echolib).
- Préfixes des pays : [cty.dat](https://www.country-files.com), de Jim Reisert AD1C.
- Carte : [Natural Earth](https://www.naturalearthdata.com).
- Réduction du bruit : [nnnoiseless](https://github.com/jneem/nnnoiseless), la version en Rust de RNNoise.
- Drapeaux de la version Windows : [Twemoji](https://github.com/twitter/twemoji) (CC-BY 4.0), dans la police de [country-flag-emoji-polyfill](https://github.com/talkjs/country-flag-emoji-polyfill), de TalkJS (MIT).
- Version Windows : GTK et les autres bibliothèques de [MSYS2](https://www.msys2.org).

## Contribuer et sécurité

- Contributions : voir [CONTRIBUTING.md](CONTRIBUTING.md).
- Failles de sécurité : signalez-les en privé, comme indiqué dans [SECURITY.md](SECURITY.md).

## Licence

LogBeamLink est un logiciel libre, distribué sous la [GNU General Public License v3.0](https://www.gnu.org/licenses/gpl-3.0.html) ou ultérieure. Le texte complet se trouve dans le fichier [LICENSE](LICENSE). Les fichiers issus d'echolink-tui gardent leur licence d'origine, GPL v2 ou ultérieure, qui permet de distribuer l'ensemble sous la GPL v3. Le détail de chaque fichier se trouve dans [packaging/copyright](packaging/copyright). Dans la version Windows, les bibliothèques de MSYS2 et la police des drapeaux gardent leurs propres licences : la liste et les textes se trouvent dans le dossier `licencas` du programme, et le code source de ces bibliothèques se trouve sur la page de chaque version.

## Avertissement

- EchoLink® est une marque déposée de Synergenix Interactive, LLC. Ce projet n'y est pas affilié et n'est pas approuvé par elle.
- LogBeamLink est fourni sans aucune garantie, selon les termes de la GPL v3 (sections 15 et 16). L'auteur n'est pas responsable des dommages ou pertes résultant de son utilisation, qu'il s'agisse de la version officielle ou d'une version modifiée.
- Quiconque modifie et distribue une version en est seul responsable.
- Les seules versions officielles sont celles publiées sur la [page des versions](https://github.com/octaviofilipepereira/LogBeamLink/releases) de ce dépôt et dans le dépôt apt de LogBeamOS (https://logbeam.org/apt).
- Le nom LogBeamLink et l'icône identifient la version officielle ; les versions modifiées doivent utiliser un autre nom (GPL v3, section 7, point e).

---

<p align="center">© 2026 Octávio Filipe Pereira Gonçalves (CT7BFV) · <a href="https://logbeam.org">logbeam.org</a></p>
