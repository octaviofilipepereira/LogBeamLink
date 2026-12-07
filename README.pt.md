<p align="center"><img src="docs/images/logo.png" width="96" alt="LogBeamLink"></p>

<h1 align="center">LogBeamLink</h1>

<p align="center"><b>Cliente para a rede EchoLink®, para o LogBeamOS e outros sistemas, Linux e Windows.</b></p>

<p align="center">
  <a href="https://github.com/octaviofilipepereira/LogBeamLink/releases"><img alt="Descarregar" src="https://img.shields.io/badge/descarregar-vers%C3%B5es-2f81f7"></a>
  <img alt="Linux (.deb)" src="https://img.shields.io/badge/Linux-.deb-e95420">
  <img alt="Linux (.rpm)" src="https://img.shields.io/badge/Linux-.rpm-51a2da">
  <img alt="Arch Linux (PKGBUILD)" src="https://img.shields.io/badge/Arch_Linux-PKGBUILD-1793d1">
  <img alt="Windows (.exe)" src="https://img.shields.io/badge/Windows-.exe-0078d4">
  <a href="https://www.gnu.org/licenses/gpl-3.0.html"><img alt="Licença GPL v3" src="https://img.shields.io/badge/licen%C3%A7a-GPL%20v3-blue"></a>
</p>

<p align="center"><b>Português</b> · <a href="README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a></p>

---

O LogBeamLink liga o computador à rede EchoLink® com o microfone e o altifalante: repetidores, links, conferências e outras estações de todo o mundo, a partir da lista do directório. Tem favoritos, alarmes, os países por continente e num mapa, uma agenda de redes e o histórico dos contactos, que se pode exportar em ADIF para qualquer programa de registo. Faz parte do [LogBeamOS](https://logbeam.org) e funciona noutros sistemas Linux (pacotes `.deb` e `.rpm`, e Arch Linux) e no Windows 10 e 11.

> ✅ **Não é preciso ter o LogBeamOS.** O LogBeamLink instala-se em qualquer sistema Linux de 64 bits com a base do Ubuntu 24.04 ou do Debian 13, ou de versões mais recentes, no Fedora 44 e 45, no openSUSE Tumbleweed, no Arch Linux e no Windows 10 e 11 de 64 bits: basta descarregar o `.deb`, o `.rpm` ou o instalador do Windows da [página de versões](https://github.com/octaviofilipepereira/LogBeamLink/releases); no Arch Linux, é construído com o `PKGBUILD`. Ver [Instalar](#instalar).

> 🛠️ **Em preparação:** a versão arm64 (Raspberry Pi) e o pacote no AUR.

**Índice:** [Funcionalidades](#funcionalidades) · [Capturas de ecrã](#capturas-de-ecrã) · [Instalar](#instalar) · [Começar](#começar) · [Privacidade](#privacidade) · [Compilar](#compilar) · [Créditos](#créditos) · [Contribuir](#contribuir-e-segurança) · [Licença](#licença)

## Funcionalidades

### Directório

| Funcionalidade | Descrição |
|---|---|
| Lista de estações | Todos, repetidores, links, conferências e utilizadores, com a bandeira do país. Procura por indicativo, local ou número do nó. Um clique no título de uma coluna ordena a lista; outro, pela ordem inversa |
| Novas | As estações que entraram no directório na última meia hora |
| Favoritos e alarmes | A estrela marca um favorito. O sino liga um alarme, que avisa quando a estação entra, sai, fica livre ou ocupada |
| Países e mapa | Os países por continente, com as estações de cada um, e o mapa do mundo |
| Contactados | Os países já contactados, tirados do histórico, com o número de ligações |

### Durante o QSO

| Funcionalidade | Descrição |
|---|---|
| Mostrador | Níveis de recepção e de transmissão, perda e jitter da recepção, duração do QSO e tempo da transmissão |
| Para transmitir | Manter carregado o botão PTT ou a barra de espaços; carregar uma vez para começar e outra para acabar; ou VOX. Cada transmissão tem o limite de 3 minutos |
| Na estação | Quem está ligado à estação ou à conferência; um clique procura o indicativo na lista |
| Conversa | Mensagens de texto com a estação ligada |
| Som | Redução de ruído (RNNoise) na recepção, sem cortar a voz das estações com ruído, e no microfone, o mesmo volume para estações fortes e fracas, e graves e agudos do microfone de −12 a +12 dB |
| Gravação | O QSO gravado num ficheiro WAV, na pasta Música/LogBeamLink |
| Teste de áudio | Liga ao *ECHOTEST* (nó 9999), que devolve o que se disse |

### Ligação e registo

| Funcionalidade | Descrição |
|---|---|
| Ligação directa ou por proxy | Directa, com as portas UDP 5198 e 5199 abertas no router, ou por proxy: o mais rápido da lista pública, escolhido automaticamente, ou um à escolha. O proxy serve para Starlink, rede móvel ou quando as portas não podem ser abertas |
| Aviso das portas | Sem proxy, avisa quando o router muda as portas, o que impede algumas estações de responder |
| Chamadas recebidas | A opção «Aceitar chamadas quando estiver livre» decide se o LogBeamLink atende quem chama. Quem estiver na lista de recusa (indicativos ou códigos de países, como PT, ES, FR) recebe a resposta de ocupado |
| Chamar CQ | O servidor do EchoLink junta duas estações que estejam a chamar CQ e que se aceitem uma à outra (línguas, tipos de estação e países); o LogBeamLink liga-se à estação que responder. As estações dos últimos contactos e as da lista de recusa ficam de fora |
| Histórico | Com quem, quando (UTC) e durante quanto tempo; duplo clique para ligar de novo. Exporta em ADIF para qualquer programa de registo |
| Agenda | As redes a horas fixas (UTC), com aviso antes e quando começam |
| Quatro línguas | Português, inglês, espanhol e francês, conforme a língua do sistema; nas outras línguas, inglês |

## Capturas de ecrã

<table>
  <tr>
    <td align="center"><a href="docs/images/pt-lista.png"><img src="docs/images/pt-lista.png" width="380" alt="Lista de estações"></a><br><sub>Lista de estações</sub></td>
    <td align="center"><a href="docs/images/pt-ligado.png"><img src="docs/images/pt-ligado.png" width="380" alt="Ligado a um repetidor"></a><br><sub>Ligado a um repetidor</sub></td>
  </tr>
  <tr>
    <td align="center"><a href="docs/images/pt-paises.png"><img src="docs/images/pt-paises.png" width="380" alt="Países por continente"></a><br><sub>Países por continente</sub></td>
    <td align="center"><a href="docs/images/pt-mapa.png"><img src="docs/images/pt-mapa.png" width="380" alt="Mapa"></a><br><sub>Mapa</sub></td>
  </tr>
  <tr>
    <td align="center"><a href="docs/images/pt-agenda.png"><img src="docs/images/pt-agenda.png" width="380" alt="Agenda de redes"></a><br><sub>Agenda de redes</sub></td>
    <td align="center"><a href="docs/images/pt-definicoes-1.png"><img src="docs/images/pt-definicoes-1.png" width="380" alt="Definições, Ligação à Internet"></a><br><sub>Definições → Ligação à Internet</sub></td>
  </tr>
</table>

## Instalar

| Sistema | Estado |
|---|---|
| LogBeamOS (vem com o sistema, a partir do LogBeamOS Update 1.0.0-6) | ✅ Disponível |
| Ubuntu 24.04 ou mais recente, Debian 13 ou mais recente e outras distribuições com a mesma base, em amd64 (`.deb`) | ✅ Disponível |
| Windows 10 e 11 de 64 bits (instalador `.exe`) | ✅ Disponível |
| Fedora 44 e 45, openSUSE Tumbleweed, em x86_64 (`.rpm`) | ✅ Disponível |
| Arch Linux, em x86_64 (`PKGBUILD`) | ✅ Disponível |
| Arch Linux no AUR | 🛠️ Em preparação |
| Raspberry Pi e outros sistemas arm64 | 🛠️ Em preparação |

### Ubuntu, Debian e outros sistemas Linux

- **Requisitos:** sistema de 64 bits (`amd64`) com pacotes `.deb`, com a base do Ubuntu 24.04 ou do Debian 13, ou de versões mais recentes. Ensaiado no LogBeamOS, num Ubuntu 24.04 limpo e num Debian 13 limpo.
- **Instalação:** descarregar o `.deb` da [página de versões](https://github.com/octaviofilipepereira/LogBeamLink/releases) e instalá-lo com `sudo apt install ./logbeamlink_X.Y.Z_amd64.deb`.
- **Confirmar o pacote:** `sha256sum logbeamlink_X.Y.Z_amd64.deb`. O resultado tem de ser igual ao SHA-256 publicado na página da versão.
- **Remover:** `sudo apt remove logbeamlink`. As definições ficam em `~/.config/logbeamlink`, o histórico em `~/.local/share/logbeamlink` e o registo de actividade em `~/.local/state/logbeamlink`.

> ⚠️ O repositório apt do LogBeamOS serve só o LogBeamOS: traz pacotes próprios do sistema, que não devem ir para outras distribuições. Nos outros sistemas, instale o `.deb` da página de versões.

### Fedora e openSUSE

- **Requisitos:** Fedora 44 ou 45 ou openSUSE Tumbleweed, de 64 bits (`x86_64`). Ensaiado num Fedora 44 limpo, num Fedora 45 limpo e num openSUSE Tumbleweed limpo.
- **Instalação:** descarregar o `.rpm` da [página de versões](https://github.com/octaviofilipepereira/LogBeamLink/releases) e instalá-lo com `sudo dnf install ./logbeamlink-X.Y.Z-1.fc44.x86_64.rpm` no Fedora, ou com `sudo zypper install --allow-unsigned-rpm ./logbeamlink-X.Y.Z-1.fc44.x86_64.rpm` no openSUSE (o pacote não tem assinatura digital).
- **Confirmar o pacote:** `sha256sum logbeamlink-X.Y.Z-1.fc44.x86_64.rpm`. O resultado tem de ser igual ao SHA-256 publicado na página da versão.
- **Remover:** `sudo dnf remove logbeamlink` ou `sudo zypper remove logbeamlink`. As definições, o histórico e o registo de actividade ficam nas mesmas pastas que no Ubuntu.

### Arch Linux

- **Requisitos:** Arch Linux (`x86_64`) com o `base-devel` e o `git`. Ensaiado num Arch Linux limpo.
- **Instalação:** o LogBeamLink é construído no computador a partir do código da versão, com o PKGBUILD do repositório [logbeamlink-arch](https://github.com/octaviofilipepereira/logbeamlink-arch), da mesma forma que um gestor do AUR o faz; o `makepkg` confirma o SHA-256 do código antes de o construir:
  ```
  git clone https://github.com/octaviofilipepereira/logbeamlink-arch.git
  cd logbeamlink-arch && makepkg -si
  ```
- **Actualizar:** na mesma pasta, `git pull && makepkg -si`.
- **Remover:** `sudo pacman -R logbeamlink`. As definições, o histórico e o registo de actividade ficam nas mesmas pastas que no Ubuntu.

O pacote no AUR chega mais tarde; o logbeamlink-arch tem os mesmos ficheiros que ele vai ter.

### No LogBeamOS

O LogBeamLink vem com o LogBeamOS, a partir do LogBeamOS Update 1.0.0-6: chega e actualiza-se pelo **Actualizar LogBeamOS**, como os outros programas de rádio. Faz parte do sistema: não é preciso instalá-lo nem se deve remover.

### Windows

- **Requisitos:** Windows 10 ou 11 de 64 bits. Não são precisos direitos de administrador. Ensaiado no Windows 11 e no Windows Server 2022.
- **Instalação:** descarregar o `LogBeamLink-Setup-X.Y.Z.exe` da [página de versões](https://github.com/octaviofilipepereira/LogBeamLink/releases) e abri-lo. O programa fica em `%LOCALAPPDATA%\Programs\LogBeamLink`, com atalho no menu Iniciar.
- **Confirmar o instalador:** no PowerShell, `Get-FileHash LogBeamLink-Setup-X.Y.Z.exe`. O resultado tem de ser igual ao SHA-256 publicado na página da versão (o PowerShell mostra-o em maiúsculas).
- **Actualizar:** instalar a versão nova por cima da anterior. As definições e o histórico mantêm-se.
- **Remover:** nas Definições do Windows, em Aplicações → Aplicações instaladas → LogBeamLink → Desinstalar. As definições e o histórico ficam em `%APPDATA%\logbeamlink` e o registo de actividade em `%LOCALAPPDATA%\logbeamlink`.

> ⚠️ O programa é gratuito e de código aberto, e é distribuído **sem assinatura digital**:
> - **SmartScreen:** o Windows pode mostrar «O Windows protegeu o seu PC». Para continuar: «Mais informações» → «Executar mesmo assim».
> - **Controlo Inteligente de Aplicações (Windows 11):** pode bloquear o instalador sem opção de continuar. Nesse caso é preciso desligá-lo em Segurança do Windows → Controlo de aplicações e do browser → Controlo Inteligente de Aplicações.

## Começar

1. É preciso um indicativo validado na rede EchoLink®, em [echolink.org](https://www.echolink.org).
2. No primeiro arranque abrem as **Definições**. No separador **Estação**, indique o indicativo pessoal (sem -L nem -R), a password do EchoLink, o nome e a localização.
3. No separador **Ligação à Internet**, escolha **Directa** se as portas UDP 5198 e 5199 estiverem abertas no router; caso contrário, ou com Starlink ou rede móvel, escolha **Proxy automático**.
4. Faça duplo clique numa estação da lista, ou indique o número do nó e carregue em **Ligar**. Para falar, use o botão **PTT** ou a barra de espaços.

> 💡 O **Teste de áudio** liga ao *ECHOTEST*, que devolve o que se disse: serve para acertar o microfone antes do primeiro QSO.

## Privacidade

- O LogBeamLink liga-se só aos servidores do EchoLink® (directório, lista pública de proxies e, para o teste de rede e o Chamar CQ, www.echolink.org), ao proxy escolhido e às estações. Ao abrir, lê também o ficheiro da versão em logbeam.org: só envia o nome e a versão do programa, e isto pode ser desligado em Definições → Sistema. Não envia mais nenhum dado para o LogBeam nem para terceiros.
- O teste de rede (na instalação, na primeira abertura e em Definições → Sistema) pede ao www.echolink.org que envie um pacote para as portas UDP 5198 e 5199. O resultado fica no computador: `/var/lib/logbeamlink/teste-rede` ou `~/.local/state/logbeamlink/teste-rede` (no Windows, `%LOCALAPPDATA%\logbeamlink\teste-rede`).
- O Chamar CQ, só quando é pedido, envia ao www.echolink.org, por HTTPS, o indicativo e a password (em Base64, como o programa oficial), o tipo de estação, o país e as escolhas da janela: línguas, tipos de estação e países aceites, e os indicativos recusados (os últimos contactos e os da lista de recusa).
- A password do EchoLink fica em `~/.config/logbeamlink/config.toml` (no Windows, em `%APPDATA%\logbeamlink\config.toml`), legível só pelo utilizador. Vai cifrada para o directório (RSA, como no programa oficial), nunca em claro.
- O registo de actividade (`~/.local/state/logbeamlink/activity.log`; no Windows, `%LOCALAPPDATA%\logbeamlink\activity.log`) fica no computador. Se o anexar a um relatório de problema, retire dele o que não quiser tornar público.

## Compilar

<details>
<summary>Instruções para compilar o LogBeamLink e o pacote</summary>

<br>

Requisitos: [Rust](https://rustup.rs) recente (ensaiado com o 1.97) e, no Ubuntu ou numa distribuição com a mesma base:

```
sudo apt install build-essential pkg-config libgtk-4-dev libasound2-dev libgsm1-dev
```

Compilar e ensaiar:

```
cargo build --release
cargo test --release
```

O ensaio de ponta a ponta liga o motor a uma estação simulada (`tests/peer.py`, em Python 3) numa rede privada, sem privilégios de administrador e sem tocar na rede do computador:

```
sh tests/run-peer-test.sh
```

Pacote `.deb`, com a versão do `Cargo.toml` (`1.0.0-rc1` no `Cargo.toml` dá `1.0.0~rc1` no pacote):

```
packaging/construir-deb.sh 1.3.0 dist
```

Pacote `.rpm` (Fedora, openSUSE) e pacote do Arch Linux, a partir do código da versão: [packaging/rpm/logbeamlink.spec](packaging/rpm/logbeamlink.spec) (`rpmbuild -ba`) e [packaging/aur/PKGBUILD](packaging/aur/PKGBUILD) (`makepkg -si`). O [.github/workflows/linux.yml](.github/workflows/linux.yml) constrói os dois, verifica-os (`rpmlint`, `namcap`) e ensaia-os em sistemas limpos.

Versão para Windows: compila-se no [MSYS2](https://www.msys2.org) (UCRT64). Os passos, do programa ao instalador, estão em [.github/workflows/windows.yml](.github/workflows/windows.yml) e em [packaging/windows](packaging/windows).

</details>

## Créditos

- O motor de rede nasceu do [echolink-tui](https://github.com/KI6UIT/echolink-tui), de Jeremy (KI6UIT), que segue o protocolo tal como o implementa o [echolib do SvxLink](https://github.com/sm0svx/svxlink/tree/master/src/echolib).
- Prefixos dos países: [cty.dat](https://www.country-files.com), de Jim Reisert AD1C.
- Mapa: [Natural Earth](https://www.naturalearthdata.com).
- Redução de ruído: [nnnoiseless](https://github.com/jneem/nnnoiseless), a versão em Rust do RNNoise.
- Bandeiras na versão para Windows: [Twemoji](https://github.com/twitter/twemoji) (CC-BY 4.0), no tipo de letra do [country-flag-emoji-polyfill](https://github.com/talkjs/country-flag-emoji-polyfill), da TalkJS (MIT).
- Versão para Windows: o GTK e as outras bibliotecas do [MSYS2](https://www.msys2.org).

## Contribuir e segurança

- Contribuições: ver [CONTRIBUTING.md](CONTRIBUTING.md).
- Falhas de segurança: comunicar em privado, como indicado em [SECURITY.md](SECURITY.md).

## Licença

O LogBeamLink é software livre, distribuído com a [GNU General Public License v3.0](https://www.gnu.org/licenses/gpl-3.0.html) ou posterior. O texto completo está no ficheiro [LICENSE](LICENSE). Os ficheiros que vêm do echolink-tui mantêm a licença original, GPL v2 ou posterior, que permite distribuir o conjunto com a GPL v3. Os pormenores de cada ficheiro estão em [packaging/copyright](packaging/copyright). Na versão para Windows, as bibliotecas do MSYS2 e o tipo de letra das bandeiras mantêm as licenças próprias: a lista e os textos estão na pasta `licencas` do programa, e o código-fonte dessas bibliotecas está na página de cada versão.

## Aviso

- EchoLink® é uma marca registada da Synergenix Interactive, LLC. Este projecto não tem ligação à Synergenix nem é aprovado por ela.
- O LogBeamLink é distribuído sem qualquer garantia, nos termos da GPL v3 (secções 15 e 16). O autor não é responsável por danos ou perdas resultantes do seu uso, seja na versão oficial, seja numa versão modificada.
- Quem modificar e distribuir uma versão é o único responsável por ela.
- As versões oficiais são só as publicadas na [página de versões](https://github.com/octaviofilipepereira/LogBeamLink/releases) deste repositório e no repositório apt do LogBeamOS (https://logbeam.org/apt).
- O nome LogBeamLink e o ícone identificam a versão oficial; as versões alteradas devem usar outro nome (GPL v3, secção 7, alínea e).

---

<p align="center">© 2026 Octávio Filipe Pereira Gonçalves (CT7BFV) · <a href="https://logbeam.org">logbeam.org</a></p>
