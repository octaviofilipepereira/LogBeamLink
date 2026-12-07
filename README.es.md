<p align="center"><img src="docs/images/logo.png" width="96" alt="LogBeamLink"></p>

<h1 align="center">LogBeamLink</h1>

<p align="center"><b>Cliente para la red EchoLink®, para LogBeamOS y otros sistemas, Linux y Windows.</b></p>

<p align="center">
  <a href="https://github.com/octaviofilipepereira/LogBeamLink/releases"><img alt="Descargar" src="https://img.shields.io/badge/descargar-versiones-2f81f7"></a>
  <img alt="Linux (.deb)" src="https://img.shields.io/badge/Linux-.deb-e95420">
  <img alt="Linux (.rpm)" src="https://img.shields.io/badge/Linux-.rpm-51a2da">
  <img alt="Arch Linux (PKGBUILD)" src="https://img.shields.io/badge/Arch_Linux-PKGBUILD-1793d1">
  <img alt="Windows (.exe)" src="https://img.shields.io/badge/Windows-.exe-0078d4">
  <a href="https://www.gnu.org/licenses/gpl-3.0.html"><img alt="Licencia GPL v3" src="https://img.shields.io/badge/licencia-GPL%20v3-blue"></a>
</p>

<p align="center"><a href="README.pt.md">Português</a> · <a href="README.md">English</a> · <b>Español</b> · <a href="README.fr.md">Français</a></p>

---

LogBeamLink conecta el ordenador a la red EchoLink® con el micrófono y el altavoz: repetidores, enlaces, conferencias y otras estaciones de todo el mundo, a partir de la lista del directorio. Tiene favoritos, alarmas, los países por continente y en un mapa, una agenda de nets y el historial de contactos, que se puede exportar en ADIF para cualquier programa de registro. Forma parte de [LogBeamOS](https://logbeam.org) y funciona en otros sistemas Linux (paquetes `.deb` y `.rpm`, y Arch Linux) y en Windows 10 y 11.

> ✅ **No hace falta tener LogBeamOS.** LogBeamLink se instala en cualquier sistema Linux de 64 bits basado en Ubuntu 24.04 o Debian 13, o en versiones posteriores, en Fedora 44 y 45, en openSUSE Tumbleweed, en Arch Linux y en Windows 10 y 11 de 64 bits: basta con descargar el `.deb`, el `.rpm` o el instalador de Windows de la [página de versiones](https://github.com/octaviofilipepereira/LogBeamLink/releases); en Arch Linux, se compila con el `PKGBUILD`. Vea [Instalar](#instalar).

> 🛠️ **En preparación:** la versión arm64 (Raspberry Pi) y el paquete en AUR.

**Índice:** [Funcionalidades](#funcionalidades) · [Capturas de pantalla](#capturas-de-pantalla) · [Instalar](#instalar) · [Primeros pasos](#primeros-pasos) · [Privacidad](#privacidad) · [Compilar](#compilar) · [Créditos](#créditos) · [Contribuir](#contribuir-y-seguridad) · [Licencia](#licencia)

## Funcionalidades

### Directorio

| Funcionalidad | Descripción |
|---|---|
| Lista de estaciones | Todos, repetidores, enlaces, conferencias y usuarios, con la bandera del país. Búsqueda por indicativo, lugar o número de nodo. Un clic en el título de una columna ordena la lista; otro, en orden inverso |
| Nuevas | Las estaciones que entraron en el directorio en la última media hora |
| Favoritos y alarmas | La estrella marca un favorito. La campana activa una alarma, que avisa cuando la estación entra, sale, queda libre u ocupada |
| Países y mapa | Los países por continente, con las estaciones de cada uno, y el mapa del mundo |
| Contactados | Los países ya contactados, tomados del historial, con el número de conexiones |

### Durante el QSO

| Funcionalidad | Descripción |
|---|---|
| Indicadores | Niveles de recepción y de transmisión, pérdida y jitter de la recepción, duración del QSO y tiempo de la transmisión |
| Para transmitir | Mantener pulsado el botón PTT o la barra espaciadora; pulsar una vez para empezar y otra para terminar; o VOX. Cada transmisión tiene un límite de 3 minutos |
| En la estación | Quién está conectado a la estación o a la conferencia; un clic busca el indicativo en la lista |
| Chat | Mensajes de texto con la estación conectada |
| Sonido | Reducción de ruido (RNNoise) en la recepción, sin cortar la voz de las estaciones con ruido, y en el micrófono, el mismo volumen para estaciones fuertes y débiles, y graves y agudos del micrófono de −12 a +12 dB |
| Grabación | El QSO grabado en un archivo WAV, en la carpeta Música/LogBeamLink |
| Prueba de audio | Conecta con *ECHOTEST* (nodo 9999), que devuelve lo que se ha dicho |

### Conexión y registro

| Funcionalidad | Descripción |
|---|---|
| Conexión directa o por proxy | Directa, con los puertos UDP 5198 y 5199 abiertos en el router, o por proxy: el más rápido de la lista pública, elegido automáticamente, o uno a elegir. El proxy sirve para Starlink, internet móvil o cuando no se pueden abrir los puertos |
| Aviso de los puertos | Sin proxy, avisa cuando el router cambia los puertos, lo que impide que algunas estaciones respondan |
| Llamadas recibidas | La opción «Aceptar llamadas cuando esté libre» decide si LogBeamLink atiende a quien llama. Quien esté en la lista de rechazo (indicativos o códigos de países, como PT, ES, FR) recibe la respuesta de ocupado |
| Llamar CQ | El servidor de EchoLink une dos estaciones que estén llamando CQ y que se acepten mutuamente (idiomas, tipos de estación y países); LogBeamLink se conecta a la estación que responda. Las estaciones de los últimos contactos y las de la lista de rechazo quedan fuera |
| Historial | Con quién, cuándo (UTC) y durante cuánto tiempo; doble clic para conectar de nuevo. Exporta en ADIF para cualquier programa de registro |
| Agenda | Las nets a horas fijas (UTC), con aviso antes y cuando empiezan |
| Cuatro idiomas | Portugués, inglés, español y francés, según el idioma del sistema; en los demás idiomas, inglés |

## Capturas de pantalla

<table>
  <tr>
    <td align="center"><a href="docs/images/es-lista.png"><img src="docs/images/es-lista.png" width="380" alt="Lista de estaciones"></a><br><sub>Lista de estaciones</sub></td>
    <td align="center"><a href="docs/images/es-ligado.png"><img src="docs/images/es-ligado.png" width="380" alt="Conectado a un repetidor"></a><br><sub>Conectado a un repetidor</sub></td>
  </tr>
  <tr>
    <td align="center"><a href="docs/images/es-paises.png"><img src="docs/images/es-paises.png" width="380" alt="Países por continente"></a><br><sub>Países por continente</sub></td>
    <td align="center"><a href="docs/images/es-mapa.png"><img src="docs/images/es-mapa.png" width="380" alt="Mapa"></a><br><sub>Mapa</sub></td>
  </tr>
  <tr>
    <td align="center"><a href="docs/images/es-agenda.png"><img src="docs/images/es-agenda.png" width="380" alt="Agenda de nets"></a><br><sub>Agenda de nets</sub></td>
    <td align="center"><a href="docs/images/es-definicoes-1.png"><img src="docs/images/es-definicoes-1.png" width="380" alt="Ajustes, Conexión a Internet"></a><br><sub>Ajustes → Conexión a Internet</sub></td>
  </tr>
</table>

## Instalar

| Sistema | Estado |
|---|---|
| LogBeamOS (viene con el sistema, desde LogBeamOS Update 1.0.0-6) | ✅ Disponible |
| Ubuntu 24.04 o posterior, Debian 13 o posterior y otras distribuciones con la misma base, en amd64 (`.deb`) | ✅ Disponible |
| Windows 10 y 11 de 64 bits (instalador `.exe`) | ✅ Disponible |
| Fedora 44 y 45, openSUSE Tumbleweed, en x86_64 (`.rpm`) | ✅ Disponible |
| Arch Linux, en x86_64 (`PKGBUILD`) | ✅ Disponible |
| Arch Linux en AUR | 🛠️ En preparación |
| Raspberry Pi y otros sistemas arm64 | 🛠️ En preparación |

### Ubuntu, Debian y otros sistemas Linux

- **Requisitos:** sistema de 64 bits (`amd64`) con paquetes `.deb`, basado en Ubuntu 24.04 o Debian 13, o en versiones posteriores. Probado en LogBeamOS, en un Ubuntu 24.04 limpio y en un Debian 13 limpio.
- **Instalación:** descargue el `.deb` de la [página de versiones](https://github.com/octaviofilipepereira/LogBeamLink/releases) e instálelo con `sudo apt install ./logbeamlink_X.Y.Z_amd64.deb`.
- **Comprobar el paquete:** `sha256sum logbeamlink_X.Y.Z_amd64.deb`. El resultado debe coincidir con el SHA-256 publicado en la página de la versión.
- **Desinstalar:** `sudo apt remove logbeamlink`. Los ajustes quedan en `~/.config/logbeamlink`, el historial en `~/.local/share/logbeamlink` y el registro de actividad en `~/.local/state/logbeamlink`.

> ⚠️ El repositorio apt de LogBeamOS es solo para LogBeamOS: trae paquetes propios del sistema, que no deben instalarse en otras distribuciones. En los demás sistemas, instale el `.deb` de la página de versiones.

### Fedora y openSUSE

- **Requisitos:** Fedora 44 o 45 u openSUSE Tumbleweed, de 64 bits (`x86_64`). Probado en un Fedora 44 limpio, en un Fedora 45 limpio y en un openSUSE Tumbleweed limpio.
- **Instalación:** descargue el `.rpm` de la [página de versiones](https://github.com/octaviofilipepereira/LogBeamLink/releases) e instálelo con `sudo dnf install ./logbeamlink-X.Y.Z-1.fc44.x86_64.rpm` en Fedora, o con `sudo zypper install --allow-unsigned-rpm ./logbeamlink-X.Y.Z-1.fc44.x86_64.rpm` en openSUSE (el paquete no tiene firma digital).
- **Comprobar el paquete:** `sha256sum logbeamlink-X.Y.Z-1.fc44.x86_64.rpm`. El resultado debe coincidir con el SHA-256 publicado en la página de la versión.
- **Desinstalar:** `sudo dnf remove logbeamlink` o `sudo zypper remove logbeamlink`. Los ajustes, el historial y el registro de actividad quedan en las mismas carpetas que en Ubuntu.

### Arch Linux

- **Requisitos:** Arch Linux (`x86_64`) con `base-devel` y `git`. Probado en un Arch Linux limpio.
- **Instalación:** LogBeamLink se compila en el ordenador a partir del código de la versión, con el PKGBUILD del repositorio [logbeamlink-arch](https://github.com/octaviofilipepereira/logbeamlink-arch), de la misma forma que lo hace un gestor de AUR; `makepkg` comprueba el SHA-256 del código antes de compilarlo:
  ```
  git clone https://github.com/octaviofilipepereira/logbeamlink-arch.git
  cd logbeamlink-arch && makepkg -si
  ```
- **Actualizar:** en la misma carpeta, `git pull && makepkg -si`.
- **Desinstalar:** `sudo pacman -R logbeamlink`. Los ajustes, el historial y el registro de actividad quedan en las mismas carpetas que en Ubuntu.

El paquete en AUR llegará más adelante; logbeamlink-arch tiene los mismos archivos que tendrá.

### En LogBeamOS

LogBeamLink viene con LogBeamOS, desde LogBeamOS Update 1.0.0-6: llega y se actualiza con **Actualizar LogBeamOS**, como los demás programas de radio. Forma parte del sistema: no hace falta instalarlo y no se debe desinstalar.

### Windows

- **Requisitos:** Windows 10 u 11 de 64 bits. No hacen falta permisos de administrador. Probado en Windows 11 y en Windows Server 2022.
- **Instalación:** descargue `LogBeamLink-Setup-X.Y.Z.exe` de la [página de versiones](https://github.com/octaviofilipepereira/LogBeamLink/releases) y ábralo. El programa queda en `%LOCALAPPDATA%\Programs\LogBeamLink`, con acceso directo en el menú Inicio.
- **Comprobar el instalador:** en PowerShell, `Get-FileHash LogBeamLink-Setup-X.Y.Z.exe`. El resultado debe coincidir con el SHA-256 publicado en la página de la versión (PowerShell lo muestra en mayúsculas).
- **Actualizar:** instale la versión nueva encima de la anterior. Los ajustes y el historial se mantienen.
- **Desinstalar:** en Configuración de Windows, Aplicaciones → Aplicaciones instaladas → LogBeamLink → Desinstalar. Los ajustes y el historial quedan en `%APPDATA%\logbeamlink` y el registro de actividad en `%LOCALAPPDATA%\logbeamlink`.

> ⚠️ El programa es gratuito y de código abierto, y se distribuye **sin firma digital**:
> - **SmartScreen:** Windows puede mostrar «Windows protegió su PC». Para continuar: «Más información» → «Ejecutar de todas formas».
> - **Control inteligente de aplicaciones (Windows 11):** puede bloquear el instalador sin opción de continuar. En ese caso hay que desactivarlo en Seguridad de Windows → Control de aplicaciones y navegador → Control inteligente de aplicaciones.

## Primeros pasos

1. Hace falta un indicativo validado en la red EchoLink®, en [echolink.org](https://www.echolink.org).
2. En el primer arranque se abren los **Ajustes**. En la pestaña **Estación**, indique su indicativo personal (sin -L ni -R), su contraseña de EchoLink, su nombre y su ubicación.
3. En la pestaña **Conexión a Internet**, elija **Directa** si los puertos UDP 5198 y 5199 están abiertos en el router; si no, o con Starlink o internet móvil, elija **Proxy automático**.
4. Haga doble clic en una estación de la lista, o indique el número de nodo y pulse **Conectar**. Para hablar, use el botón **PTT** o la barra espaciadora.

> 💡 La **Prueba de audio** conecta con *ECHOTEST*, que devuelve lo que se ha dicho: sirve para ajustar el micrófono antes del primer QSO.

## Privacidad

- LogBeamLink solo se conecta a los servidores de EchoLink® (directorio, lista pública de proxies y, para la prueba de red y Llamar CQ, www.echolink.org), al proxy elegido y a las estaciones. Al abrir, lee también el archivo de la versión en logbeam.org: solo envía el nombre y la versión del programa, y esto se puede desactivar en Ajustes → Sistema. No envía ningún otro dato a LogBeam ni a terceros.
- La prueba de red (en la instalación, en la primera apertura y en Ajustes → Sistema) pide a www.echolink.org que envíe un paquete a los puertos UDP 5198 y 5199. El resultado queda en el ordenador: `/var/lib/logbeamlink/teste-rede` o `~/.local/state/logbeamlink/teste-rede` (en Windows, `%LOCALAPPDATA%\logbeamlink\teste-rede`).
- Llamar CQ, solo cuando se pide, envía a www.echolink.org, por HTTPS, el indicativo y la contraseña (en Base64, como el programa oficial), el tipo de estación, el país y lo elegido en la ventana: idiomas, tipos de estación y países aceptados, y los indicativos rechazados (los últimos contactos y los de la lista de rechazo).
- La contraseña de EchoLink se guarda en `~/.config/logbeamlink/config.toml` (en Windows, en `%APPDATA%\logbeamlink\config.toml`), legible solo por el usuario. Va cifrada al directorio (RSA, como en el programa oficial), nunca en claro.
- El registro de actividad (`~/.local/state/logbeamlink/activity.log`; en Windows, `%LOCALAPPDATA%\logbeamlink\activity.log`) se queda en el ordenador. Si lo adjunta a un informe de error, quite lo que no quiera hacer público.

## Compilar

<details>
<summary>Instrucciones para compilar LogBeamLink y su paquete</summary>

<br>

Requisitos: [Rust](https://rustup.rs) reciente (probado con la 1.97) y, en Ubuntu o en una distribución con la misma base:

```
sudo apt install build-essential pkg-config libgtk-4-dev libasound2-dev libgsm1-dev
```

Compilar y probar:

```
cargo build --release
cargo test --release
```

La prueba de extremo a extremo conecta el motor a una estación simulada (`tests/peer.py`, en Python 3) en una red privada, sin privilegios de administrador y sin tocar la red del ordenador:

```
sh tests/run-peer-test.sh
```

Paquete `.deb`, con la versión de `Cargo.toml` (`1.0.0-rc1` en `Cargo.toml` da `1.0.0~rc1` en el paquete):

```
packaging/construir-deb.sh 1.2.0 dist
```

Paquete `.rpm` (Fedora, openSUSE) y paquete de Arch Linux, a partir del código de la versión: [packaging/rpm/logbeamlink.spec](packaging/rpm/logbeamlink.spec) (`rpmbuild -ba`) y [packaging/aur/PKGBUILD](packaging/aur/PKGBUILD) (`makepkg -si`). [.github/workflows/linux.yml](.github/workflows/linux.yml) compila los dos, los comprueba (`rpmlint`, `namcap`) y los prueba en sistemas limpios.

Versión para Windows: se compila en [MSYS2](https://www.msys2.org) (UCRT64). Los pasos, del programa al instalador, están en [.github/workflows/windows.yml](.github/workflows/windows.yml) y en [packaging/windows](packaging/windows).

</details>

## Créditos

- El motor de red nació de [echolink-tui](https://github.com/KI6UIT/echolink-tui), de Jeremy (KI6UIT), que sigue el protocolo tal como lo implementa la [echolib de SvxLink](https://github.com/sm0svx/svxlink/tree/master/src/echolib).
- Prefijos de los países: [cty.dat](https://www.country-files.com), de Jim Reisert AD1C.
- Mapa: [Natural Earth](https://www.naturalearthdata.com).
- Reducción de ruido: [nnnoiseless](https://github.com/jneem/nnnoiseless), la versión en Rust de RNNoise.
- Banderas en la versión para Windows: [Twemoji](https://github.com/twitter/twemoji) (CC-BY 4.0), en la fuente de [country-flag-emoji-polyfill](https://github.com/talkjs/country-flag-emoji-polyfill), de TalkJS (MIT).
- Versión para Windows: GTK y las demás bibliotecas de [MSYS2](https://www.msys2.org).

## Contribuir y seguridad

- Contribuciones: véase [CONTRIBUTING.md](CONTRIBUTING.md).
- Fallos de seguridad: comuníquelos en privado, como se indica en [SECURITY.md](SECURITY.md).

## Licencia

LogBeamLink es software libre, distribuido bajo la [GNU General Public License v3.0](https://www.gnu.org/licenses/gpl-3.0.html) o posterior. El texto completo está en el archivo [LICENSE](LICENSE). Los archivos que vienen de echolink-tui mantienen su licencia original, GPL v2 o posterior, que permite distribuir el conjunto bajo la GPL v3. Los detalles de cada archivo están en [packaging/copyright](packaging/copyright). En la versión para Windows, las bibliotecas de MSYS2 y la fuente de las banderas mantienen sus propias licencias: la lista y los textos están en la carpeta `licencas` del programa, y el código fuente de esas bibliotecas está en la página de cada versión.

## Aviso

- EchoLink® es una marca registrada de Synergenix Interactive, LLC. Este proyecto no está afiliado a ella ni cuenta con su aprobación.
- LogBeamLink se distribuye sin ninguna garantía, en los términos de la GPL v3 (secciones 15 y 16). El autor no se hace responsable de daños o pérdidas derivados de su uso, ya sea de la versión oficial o de una versión modificada.
- Quien modifique y distribuya una versión es el único responsable de ella.
- Las únicas versiones oficiales son las publicadas en la [página de versiones](https://github.com/octaviofilipepereira/LogBeamLink/releases) de este repositorio y en el repositorio apt de LogBeamOS (https://logbeam.org/apt).
- El nombre LogBeamLink y el icono identifican la versión oficial; las versiones modificadas deben usar otro nombre (GPL v3, sección 7, apartado e).

---

<p align="center">© 2026 Octávio Filipe Pereira Gonçalves (CT7BFV) · <a href="https://logbeam.org">logbeam.org</a></p>
