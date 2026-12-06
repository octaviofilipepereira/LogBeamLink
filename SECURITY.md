# Segurança · Security · Seguridad · Sécurité

[Português](#português) · [English](#english) · [Español](#español) · [Français](#français)

---

## Português

### Versões com suporte

Só a versão mais recente, publicada na [página de versões](https://github.com/octaviofilipepereira/LogBeamLink/releases) deste repositório e no repositório apt do LogBeamOS, recebe correcções de segurança.

### Comunicar uma falha

**Não abra uma *issue* pública** para falhas de segurança. Use a comunicação privada do GitHub: separador **Security** deste repositório → **Report a vulnerability**. Só o autor vê o relatório.

Inclua, se possível:

- a versão do LogBeamLink e do sistema;
- os passos para reproduzir a falha;
- o efeito (por exemplo, um pacote de rede que faça o programa falhar, uma ligação que a lista de recusa devia impedir, a exposição da password do EchoLink);
- uma proposta de correcção, se a tiver.

A recepção é confirmada no prazo de 7 dias. A correcção é publicada numa versão nova, e a falha só é descrita publicamente depois disso. Se quiser, o seu indicativo ou nome aparece nas notas da versão.

### O que está no âmbito

- O LogBeamLink e o seu pacote `.deb` (este repositório).
- Falhas no servidor do LogBeam (logbeam.org) podem ser comunicadas pelo mesmo canal.
- Os servidores e o protocolo do EchoLink® não são deste projecto.

### Medidas de segurança já em vigor

- A password do EchoLink fica em `~/.config/logbeamlink/config.toml`, legível só pelo utilizador, e não é escrita no registo de actividade.
- O programa não precisa de privilégios de administrador e não abre portas no router (não usa UPnP).
- As chamadas recebidas podem ser desligadas, e a lista de recusa responde «ocupado» a indicativos ou países.
- O programa é escrito em Rust. O único código `unsafe` é a ligação à libgsm (`src/gsm.rs`), que descodifica o áudio GSM recebido.

---

## English

### Supported versions

Only the latest release, published on this repository's [releases page](https://github.com/octaviofilipepereira/LogBeamLink/releases) and in the LogBeamOS apt repository, receives security fixes.

### Reporting a vulnerability

**Do not open a public issue** for security problems. Use GitHub private reporting: this repository's **Security** tab → **Report a vulnerability**. Only the author sees the report.

If possible, include:

- the LogBeamLink version and the system;
- the steps to reproduce it;
- the impact (for example, a network packet that makes the program fail, a connection the refusal list should have stopped, exposure of the EchoLink password);
- a suggested fix, if you have one.

Receipt is acknowledged within 7 days. The fix is published in a new release, and the issue is only described publicly after that. If you wish, your callsign or name is credited in the release notes.

### Scope

- LogBeamLink and its `.deb` package (this repository).
- Issues in the LogBeam server (logbeam.org) may be reported through the same channel.
- The EchoLink® servers and protocol are not part of this project.

### Practices already in place

- The EchoLink password is kept in `~/.config/logbeamlink/config.toml`, readable only by the user, and is not written to the activity log.
- The program needs no administrator rights and opens no ports on the router (it does not use UPnP).
- Incoming calls can be turned off, and the refusal list answers “busy” to callsigns or countries.
- The program is written in Rust. The only `unsafe` code is the binding to libgsm (`src/gsm.rs`), which decodes the received GSM audio.

---

## Español

### Versiones con soporte

Solo la versión más reciente, publicada en la [página de versiones](https://github.com/octaviofilipepereira/LogBeamLink/releases) de este repositorio y en el repositorio apt de LogBeamOS, recibe correcciones de seguridad.

### Comunicar un fallo

**No abra una *issue* pública** para fallos de seguridad. Use la comunicación privada de GitHub: pestaña **Security** de este repositorio → **Report a vulnerability**. Solo el autor ve el informe.

Incluya, si es posible:

- la versión de LogBeamLink y del sistema;
- los pasos para reproducir el fallo;
- el efecto (por ejemplo, un paquete de red que haga fallar el programa, una conexión que la lista de rechazo debía impedir, la exposición de la contraseña de EchoLink);
- una propuesta de corrección, si la tiene.

La recepción se confirma en un plazo de 7 días. La corrección se publica en una versión nueva, y el fallo solo se describe públicamente después. Si lo desea, su indicativo o nombre aparece en las notas de la versión.

### Alcance

- LogBeamLink y su paquete `.deb` (este repositorio).
- Los fallos en el servidor de LogBeam (logbeam.org) pueden comunicarse por el mismo canal.
- Los servidores y el protocolo de EchoLink® no forman parte de este proyecto.

### Buenas prácticas ya aplicadas

- La contraseña de EchoLink se guarda en `~/.config/logbeamlink/config.toml`, legible solo por el usuario, y no se escribe en el registro de actividad.
- El programa no necesita privilegios de administrador y no abre puertos en el router (no usa UPnP).
- Las llamadas recibidas se pueden desactivar, y la lista de rechazo responde «ocupado» a indicativos o países.
- El programa está escrito en Rust. El único código `unsafe` es el enlace con libgsm (`src/gsm.rs`), que descodifica el audio GSM recibido.

---

## Français

### Versions prises en charge

Seule la dernière version, publiée sur la [page des versions](https://github.com/octaviofilipepereira/LogBeamLink/releases) de ce dépôt et dans le dépôt apt de LogBeamOS, reçoit des correctifs de sécurité.

### Signaler une faille

**N'ouvrez pas d'*issue* publique** pour une faille de sécurité. Utilisez le signalement privé de GitHub : onglet **Security** de ce dépôt → **Report a vulnerability**. Seul l'auteur voit le signalement.

Indiquez, si possible :

- la version de LogBeamLink et du système ;
- les étapes pour reproduire la faille ;
- l'impact (par exemple, un paquet réseau qui fait planter le logiciel, une connexion que la liste de refus aurait dû empêcher, l'exposition du mot de passe EchoLink) ;
- une proposition de correction, si vous en avez une.

La réception est confirmée sous 7 jours. Le correctif est publié dans une nouvelle version, et la faille n'est décrite publiquement qu'ensuite. Si vous le souhaitez, votre indicatif ou votre nom figure dans les notes de version.

### Périmètre

- LogBeamLink et son paquet `.deb` (ce dépôt).
- Les failles du serveur LogBeam (logbeam.org) peuvent être signalées par le même canal.
- Les serveurs et le protocole EchoLink® ne font pas partie de ce projet.

### Bonnes pratiques déjà en place

- Le mot de passe EchoLink est conservé dans `~/.config/logbeamlink/config.toml`, lisible uniquement par l'utilisateur, et n'est pas écrit dans le journal d'activité.
- Le logiciel n'a pas besoin de droits d'administrateur et n'ouvre aucun port sur le routeur (il n'utilise pas UPnP).
- Les appels reçus peuvent être désactivés, et la liste de refus répond « occupé » aux indicatifs ou aux pays.
- Le logiciel est écrit en Rust. Le seul code `unsafe` est la liaison avec libgsm (`src/gsm.rs`), qui décode l'audio GSM reçu.
