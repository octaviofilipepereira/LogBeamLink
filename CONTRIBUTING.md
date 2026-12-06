# Contribuir · Contributing · Contribuir · Contribuer

[Português](#português) · [English](#english) · [Español](#español) · [Français](#français)

---

## Português

Contribuições são bem-vindas: correcções, melhorias, traduções, ensaios com outras estações e programas EchoLink®, e relatórios de problemas.

### *Issues*

- Antes de abrir uma, veja se já existe uma igual.
- Indique a versão do LogBeamLink (em «Acerca») e do sistema, a ligação (directa ou por proxy), a estação ou o nó envolvido, o que esperava e o que aconteceu.
- O registo de actividade (`~/.local/state/logbeamlink/activity.log`) ajuda muito. Retire dele o que não quiser tornar público.
- Falhas de segurança **não** vão para as *issues*: ver [SECURITY.md](SECURITY.md).
- Pode escrever em português ou em inglês.

### *Pull requests*

1. Os *pull requests* são feitos para o ramo **`unstable`**. O `main` só recebe o que já foi verificado no `unstable`.
2. Uma alteração por *pull request*, com uma descrição do que muda e porquê.
3. O código tem de compilar sem avisos (`cargo build --release`) e passar em todos os ensaios (`cargo test --release`). Cada alteração de comportamento vem acompanhada dos ensaios que a verificam. Nos ensaios do protocolo, a ordem e o conteúdo dos pacotes vêm, sempre que possível, de uma captura real, sem dados pessoais.
4. Textos da interface: em `src/bin/logbeamlink/textos.rs`, sempre nas quatro línguas (PT, EN, ES, FR). Um ensaio falha se faltar algum texto ou se o português tiver formas do Brasil.
5. Horas HH:MM em 24 h; QSOs, histórico e agenda em UTC.
6. Não são permitidos segredos no código: passwords, chaves ou endereços internos. Nos ensaios, use só endereços locais ou reservados para documentação.
7. Cada ficheiro novo começa com o cabeçalho de autoria e licença (GPL v3) que os restantes ficheiros do projecto já têm. Exemplo: as três primeiras linhas de `src/bin/logbeamlink/main.rs`.

### Reconhecimento

Se quiser, o seu indicativo ou nome aparece nas notas da versão que inclui a sua contribuição (código, tradução, ensaios ou relatório de problema). Basta indicá-lo na *issue* ou no *pull request*.

### Licença das contribuições

O projecto é distribuído com a [GNU General Public License v3.0](https://www.gnu.org/licenses/gpl-3.0.html) ou posterior. Ao enviar uma contribuição, aceita que seja distribuída com a mesma licença.

### Compilar e ensaiar

Ver a secção "Compilar" do [README.pt.md](README.pt.md#compilar).

---

## English

Contributions are welcome: fixes, improvements, translations, testing with other EchoLink® stations and programs, and bug reports.

### Issues

- Before opening one, check whether it already exists.
- Include the LogBeamLink version (in “About”) and the system version, the connection (direct or through a proxy), the station or node involved, what you expected and what happened.
- The activity log (`~/.local/state/logbeamlink/activity.log`) helps a lot. Remove anything you do not want to make public.
- Security issues do **not** go into issues: see [SECURITY.md](SECURITY.md).
- You may write in Portuguese or English.

### Pull requests

1. Pull requests target the **`unstable`** branch. `main` only receives what has already been verified on `unstable`.
2. One change per pull request, with a description of what changes and why.
3. The code must build with no warnings (`cargo build --release`) and pass every test (`cargo test --release`). Every change in behaviour comes with the tests that check it. In protocol tests, the order and content of the packets come, whenever possible, from a real capture, with personal data removed.
4. Interface texts: in `src/bin/logbeamlink/textos.rs`, always in the four languages (PT, EN, ES, FR). A test fails if any text is missing or if the Portuguese uses Brazilian forms.
5. Times HH:MM in 24 h; QSOs, history and schedule in UTC.
6. Secrets are not allowed in the code: passwords, keys or internal addresses. In tests, use only local addresses or addresses reserved for documentation.
7. Every new file starts with the authorship and licence header (GPL v3) that the project's other files already have. Example: the first three lines of `src/bin/logbeamlink/main.rs`.

### Credit

If you wish, your callsign or name appears in the release notes of the version that includes your contribution (code, translation, testing or a bug report). Just say so in the issue or pull request.

### Licence of contributions

The project is distributed under the [GNU General Public License v3.0](https://www.gnu.org/licenses/gpl-3.0.html) or later. By submitting a contribution, you agree that it is distributed under the same licence.

### Building and testing

See the "Building" section of [README.md](README.md#building).

---

## Español

Las contribuciones son bienvenidas: correcciones, mejoras, traducciones, pruebas con otras estaciones y programas EchoLink®, e informes de problemas.

### *Issues*

- Antes de abrir una, compruebe si ya existe una igual.
- Indique la versión de LogBeamLink (en «Acerca de») y del sistema, la conexión (directa o por proxy), la estación o el nodo implicado, lo que esperaba y lo que ocurrió.
- El registro de actividad (`~/.local/state/logbeamlink/activity.log`) ayuda mucho. Quite de él lo que no quiera hacer público.
- Los fallos de seguridad **no** van a las *issues*: vea [SECURITY.md](SECURITY.md).
- Puede escribir en portugués o en inglés.

### *Pull requests*

1. Los *pull requests* se hacen a la rama **`unstable`**. `main` solo recibe lo que ya se ha verificado en `unstable`.
2. Un cambio por *pull request*, con una descripción de lo que cambia y por qué.
3. El código debe compilar sin avisos (`cargo build --release`) y superar todas las pruebas (`cargo test --release`). Cada cambio de comportamiento va acompañado de las pruebas que lo verifican. En las pruebas del protocolo, el orden y el contenido de los paquetes vienen, siempre que sea posible, de una captura real, sin datos personales.
4. Textos de la interfaz: en `src/bin/logbeamlink/textos.rs`, siempre en los cuatro idiomas (PT, EN, ES, FR). Una prueba falla si falta algún texto o si el portugués tiene formas de Brasil.
5. Horas HH:MM en 24 h; QSOs, historial y agenda en UTC.
6. No se permiten secretos en el código: contraseñas, claves o direcciones internas. En las pruebas, use solo direcciones locales o reservadas para documentación.
7. Cada archivo nuevo empieza con la cabecera de autoría y licencia (GPL v3) que ya tienen los demás archivos del proyecto. Ejemplo: las tres primeras líneas de `src/bin/logbeamlink/main.rs`.

### Reconocimiento

Si lo desea, su indicativo o nombre aparece en las notas de la versión que incluye su contribución (código, traducción, pruebas o informe de problema). Basta con indicarlo en la *issue* o en el *pull request*.

### Licencia de las contribuciones

El proyecto se distribuye con la [GNU General Public License v3.0](https://www.gnu.org/licenses/gpl-3.0.html) o posterior. Al enviar una contribución, acepta que se distribuya con la misma licencia.

### Compilar y probar

Vea la sección «Compilar» de [README.es.md](README.es.md#compilar).

---

## Français

Les contributions sont les bienvenues : corrections, améliorations, traductions, tests avec d'autres stations et logiciels EchoLink®, et signalements de problèmes.

### *Issues*

- Avant d'en ouvrir une, vérifiez qu'elle n'existe pas déjà.
- Indiquez la version de LogBeamLink (dans « À propos ») et du système, la connexion (directe ou par proxy), la station ou le nœud concerné, ce que vous attendiez et ce qui s'est passé.
- Le journal d'activité (`~/.local/state/logbeamlink/activity.log`) aide beaucoup. Retirez-en ce que vous ne voulez pas rendre public.
- Les failles de sécurité **ne** vont **pas** dans les *issues* : voir [SECURITY.md](SECURITY.md).
- Vous pouvez écrire en portugais ou en anglais.

### *Pull requests*

1. Les *pull requests* visent la branche **`unstable`**. `main` ne reçoit que ce qui a déjà été vérifié sur `unstable`.
2. Une modification par *pull request*, avec une description de ce qui change et pourquoi.
3. Le code doit compiler sans avertissements (`cargo build --release`) et réussir tous les tests (`cargo test --release`). Chaque changement de comportement s'accompagne des tests qui le vérifient. Dans les tests du protocole, l'ordre et le contenu des paquets proviennent, autant que possible, d'une capture réelle, sans données personnelles.
4. Textes de l'interface : dans `src/bin/logbeamlink/textos.rs`, toujours dans les quatre langues (PT, EN, ES, FR). Un test échoue s'il manque un texte ou si le portugais contient des formes brésiliennes.
5. Heures HH:MM sur 24 h ; QSO, historique et agenda en UTC.
6. Les secrets ne sont pas autorisés dans le code : mots de passe, clés ou adresses internes. Dans les tests, n'utilisez que des adresses locales ou réservées à la documentation.
7. Chaque nouveau fichier commence par l'en-tête d'auteur et de licence (GPL v3) que les autres fichiers du projet ont déjà. Exemple : les trois premières lignes de `src/bin/logbeamlink/main.rs`.

### Remerciements

Si vous le souhaitez, votre indicatif ou votre nom figure dans les notes de la version qui inclut votre contribution (code, traduction, tests ou signalement de problème). Il suffit de l'indiquer dans l'*issue* ou la *pull request*.

### Licence des contributions

Le projet est distribué sous la [GNU General Public License v3.0](https://www.gnu.org/licenses/gpl-3.0.html) ou ultérieure. En envoyant une contribution, vous acceptez qu'elle soit distribuée sous la même licence.

### Compiler et tester

Voir la section « Compiler » de [README.fr.md](README.fr.md#compiler).
