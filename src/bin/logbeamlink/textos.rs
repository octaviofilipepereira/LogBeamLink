// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! The window's texts in Portuguese (Portugal), English, Spanish and French. Each key has its four texts on one
//! line, so no language can miss one. The language is the session's (LANGUAGE, LC_ALL, LC_MESSAGES, LANG; on
//! Windows, the system's); any other language gets English.

use echolink::msg::Msg;
use std::collections::HashMap;
use std::sync::OnceLock;

/// key, [pt, en, es, fr]
const TEXTOS: &[(&str, [&str; 4])] = &[
    ("app_desc", ["Cliente para a rede EchoLink®", "Client for the EchoLink® network", "Cliente para la red EchoLink®", "Client pour le réseau EchoLink®"]),
    // directory state and route, in the header
    ("st_logging_in", ["A entrar no directório…", "Logging in…", "Entrando en el directorio…", "Connexion à l’annuaire…"]),
    ("st_online", ["Disponível", "Online", "Disponible", "Disponible"]),
    ("st_busy", ["Ocupado", "Busy", "Ocupado", "Occupé"]),
    ("st_off", ["Desligado", "Off", "Desconectado", "Hors ligne"]),
    ("st_error", ["Erro no directório", "Directory error", "Error en el directorio", "Erreur d’annuaire"]),
    ("st_logging_off", ["A sair do directório…", "Logging off…", "Saliendo del directorio…", "Déconnexion de l’annuaire…"]),
    ("rt_direct", ["ligação directa", "direct connection", "conexión directa", "connexion directe"]),
    ("rt_proxy", ["pelo proxy {proxy}", "via proxy {proxy}", "por el proxy {proxy}", "via le proxy {proxy}"]),
    ("rt_proxy_down", ["proxy sem ligação", "proxy not connected", "proxy sin conexión", "proxy non connecté"]),
    ("no_settings", ["Sem definições", "No settings", "Sin ajustes", "Aucun paramètre"]),
    // header buttons
    ("b_refresh", ["Actualizar a lista", "Refresh the list", "Actualizar la lista", "Actualiser la liste"]),
    ("b_settings", ["Definições", "Settings", "Ajustes", "Paramètres"]),
    ("b_about", ["Acerca do LogBeamLink", "About LogBeamLink", "Acerca de LogBeamLink", "À propos de LogBeamLink"]),
    // station list
    ("search", ["Procurar indicativo, local ou n.º do nó", "Search callsign, place or node number", "Buscar indicativo, lugar o n.º de nodo", "Chercher un indicatif, un lieu ou un n° de nœud"]),
    ("c_call", ["Indicativo", "Callsign", "Indicativo", "Indicatif"]),
    ("c_node", ["Nó", "Node", "Nodo", "Nœud"]),
    ("c_place", ["Local", "Location", "Ubicación", "Lieu"]),
    ("busy", ["ocupado", "busy", "ocupado", "occupé"]),
    ("t_fav", ["Favorito", "Favorite", "Favorito", "Favori"]),
    ("count", ["{n} de {total} estações", "{n} of {total} stations", "{n} de {total} estaciones", "{n} sur {total} stations"]),
    // connection panel
    ("not_connected", ["Sem ligação", "Not connected", "Sin conexión", "Non connecté"]),
    ("not_connected_hint", ["Faça duplo clique numa estação da lista ou indique o número do nó.", "Double-click a station in the list or enter a node number.", "Haga doble clic en una estación de la lista o indique el número de nodo.", "Double-cliquez sur une station de la liste ou indiquez le numéro du nœud."]),
    ("calling", ["A chamar {label}…", "Calling {label}…", "Llamando a {label}…", "Appel de {label}…"]),
    ("connected_to", ["Ligado a {callsign}", "Connected to {callsign}", "Conectado a {callsign}", "Connecté à {callsign}"]),
    ("node_ph", ["N.º do nó", "Node number", "N.º de nodo", "N° de nœud"]),
    ("b_connect", ["Ligar", "Connect", "Conectar", "Connecter"]),
    ("b_disconnect", ["Desligar", "Disconnect", "Desconectar", "Déconnecter"]),
    ("b_echotest", ["Teste de áudio (ECHOTEST)", "Audio test (ECHOTEST)", "Prueba de audio (ECHOTEST)", "Test audio (ECHOTEST)"]),
    ("messages", ["Mensagens", "Messages", "Mensajes", "Messages"]),
    ("chat_ph", ["Mensagem para a estação ligada", "Message to the connected station", "Mensaje para la estación conectada", "Message à la station connectée"]),
    ("b_send", ["Enviar", "Send", "Enviar", "Envoyer"]),
    ("n_incoming", ["Chamada recebida de {callsign}", "Incoming call from {callsign}", "Llamada entrante de {callsign}", "Appel entrant de {callsign}"]),
    // navigation (layout D)
    ("nav_dir", ["Directório", "Directory", "Directorio", "Annuaire"]),
    ("nav_mine", ["Minhas", "Mine", "Mías", "Les miennes"]),
    ("n_all", ["Todos", "All", "Todos", "Tous"]),
    ("n_rep", ["Repetidores", "Repeaters", "Repetidores", "Relais"]),
    ("n_link", ["Links", "Links", "Enlaces", "Liaisons"]),
    ("n_conf", ["Conferências", "Conferences", "Conferencias", "Conférences"]),
    ("n_user", ["Utilizadores", "Users", "Usuarios", "Utilisateurs"]),
    ("n_fav", ["Favoritos", "Favorites", "Favoritos", "Favoris"]),
    ("n_hist", ["Histórico", "History", "Historial", "Historique"]),
    ("k_rep", ["Repetidor", "Repeater", "Repetidor", "Relais"]),
    ("k_link", ["Link", "Link", "Enlace", "Liaison"]),
    ("k_conf", ["Conferência", "Conference", "Conferencia", "Conférence"]),
    ("k_user", ["Utilizador", "User", "Usuario", "Utilisateur"]),
    ("c_linked", ["Ligados", "Connected", "Conectados", "Connectés"]),
    ("count_hint", ["{n} de {total} estações · duplo clique para ligar", "{n} of {total} stations · double-click to connect", "{n} de {total} estaciones · doble clic para conectar", "{n} sur {total} stations · double-cliquez pour vous connecter"]),
    // history
    ("h_date", ["Data", "Date", "Fecha", "Date"]),
    ("h_time", ["Hora (UTC)", "Time (UTC)", "Hora (UTC)", "Heure (UTC)"]),
    ("h_dur", ["Duração", "Duration", "Duración", "Durée"]),
    ("h_count", ["{n} ligações no histórico · duplo clique para ligar de novo", "{n} connections in the history · double-click to connect again", "{n} conexiones en el historial · doble clic para conectar de nuevo", "{n} connexions dans l’historique · double-cliquez pour vous reconnecter"]),
    ("h_not_saved", ["Não foi possível guardar o histórico: {detail}", "Couldn't save the history: {detail}", "No se pudo guardar el historial: {detail}", "Impossible d’enregistrer l’historique : {detail}"]),
    // display
    ("v_free", ["LIVRE", "IDLE", "LIBRE", "LIBRE"]),
    ("v_calling", ["A CHAMAR", "CALLING", "LLAMANDO", "APPEL"]),
    ("v_connected", ["LIGADO", "CONNECTED", "CONECTADO", "CONNECTÉ"]),
    ("v_rx", ["A RECEBER", "RECEIVING", "RECIBIENDO", "RÉCEPTION"]),
    ("v_tx", ["A TRANSMITIR", "TRANSMITTING", "TRANSMITIENDO", "ÉMISSION"]),
    ("v_since", ["em QSO desde as {hhmm} UTC", "in QSO since {hhmm} UTC", "en QSO desde las {hhmm} UTC", "en QSO depuis {hhmm} UTC"]),
    ("v_utc", ["{hhmm} UTC", "{hhmm} UTC", "{hhmm} UTC", "{hhmm} UTC"]),
    ("v_node", ["nó {node}", "node {node}", "nodo {node}", "nœud {node}"]),
    ("v_me", ["A sua estação: {callsign} · {place}", "Your station: {callsign} · {place}", "Su estación: {callsign} · {place}", "Votre station : {callsign} · {place}"]),
    // talk button
    ("ptt_hint", ["carregar · espaço", "hold · space", "pulsar · espacio", "maintenir · espace"]),
    ("ptt_off", ["sem ligação", "not connected", "sin conexión", "non connecté"]),
    ("b_test", ["Teste de áudio", "Audio test", "Prueba de audio", "Test audio"]),
    // status bar
    ("sb_dir", ["Directório", "Directory", "Directorio", "Annuaire"]),
    ("sb_proxy_ms", ["Proxy {proxy} · {ms} ms", "Proxy {proxy} · {ms} ms", "Proxy {proxy} · {ms} ms", "Proxy {proxy} · {ms} ms"]),
    ("sb_proxy", ["Proxy {proxy}", "Proxy {proxy}", "Proxy {proxy}", "Proxy {proxy}"]),
    ("sb_direct", ["Ligação directa", "Direct connection", "Conexión directa", "Connexion directe"]),
    ("sb_sound", ["Mic.: {mic} · Altif.: {spk}", "Mic: {mic} · Speaker: {spk}", "Mic.: {mic} · Altavoz: {spk}", "Micro : {mic} · HP : {spk}"]),
    ("sb_nosound", ["Sem som", "No sound", "Sin sonido", "Pas de son"]),
    ("sb_utc", ["{date} · {hhmm} UTC", "{date} · {hhmm} UTC", "{date} · {hhmm} UTC", "{date} · {hhmm} UTC"]),
    ("rt_proxy_ms", ["pelo proxy {proxy} ({ms} ms)", "via proxy {proxy} ({ms} ms)", "por el proxy {proxy} ({ms} ms)", "via le proxy {proxy} ({ms} ms)"]),
    // engine messages (echolink::msg::Msg)
    ("m_audio", ["Som: {detail}", "Audio: {detail}", "Audio: {detail}", "Son : {detail}"]),
    ("m_audio_error", [
        "Sem som ({detail}). A lista e o chat funcionam; para falar e ouvir, verifique o microfone e o altifalante e abra de novo o LogBeamLink.",
        "No sound ({detail}). The list and chat work; to talk and listen, check the microphone and speaker and open LogBeamLink again.",
        "Sin sonido ({detail}). La lista y el chat funcionan; para hablar y escuchar, compruebe el micrófono y el altavoz y abra de nuevo LogBeamLink.",
        "Pas de son ({detail}). La liste et le chat fonctionnent ; pour parler et écouter, vérifiez le micro et le haut-parleur puis rouvrez LogBeamLink.",
    ]),
    ("m_calling", ["A chamar {label} ({ip})…", "Calling {label} ({ip})…", "Llamando a {label} ({ip})…", "Appel de {label} ({ip})…"]),
    ("m_chat_not_sent", ["Sem ligação: a mensagem não foi enviada.", "Not connected: the message was not sent.", "Sin conexión: el mensaje no se envió.", "Non connecté : le message n’a pas été envoyé."]),
    ("m_disc_quit", ["Desligado (o LogBeamLink foi fechado).", "Disconnected (LogBeamLink was closed).", "Desconectado (se cerró LogBeamLink).", "Déconnecté (LogBeamLink a été fermé)."]),
    ("m_disc_switching", ["Desligado (mudança de estação).", "Disconnected (switching stations).", "Desconectado (cambio de estación).", "Déconnecté (changement de station)."]),
    ("m_disc_user", ["Desligado.", "Disconnected.", "Desconectado.", "Déconnecté."]),
    ("m_peer_disc", ["A outra estação desligou.", "The other station disconnected.", "La otra estación se desconectó.", "L’autre station s’est déconnectée."]),
    ("m_incoming", ["Ligação recebida de {callsign} ({ip}).", "Incoming connection from {callsign} ({ip}).", "Conexión entrante de {callsign} ({ip}).", "Connexion entrante de {callsign} ({ip})."]),
    ("m_refused", [
        "Recusada a ligação de {callsign} (ocupado, ou chamadas recebidas desligadas nas Definições).",
        "Refused a connection from {callsign} (busy, or incoming calls turned off in Settings).",
        "Rechazada la conexión de {callsign} (ocupado, o llamadas entrantes desactivadas en Ajustes).",
        "Connexion de {callsign} refusée (occupé, ou appels entrants désactivés dans les Paramètres).",
    ]),
    ("m_connected", ["Ligado a {callsign}.", "Connected to {callsign}.", "Conectado a {callsign}.", "Connecté à {callsign}."]),
    ("m_tx_limit", ["Limite de transmissão (3 min) atingido: a transmissão parou.", "Transmit time limit (3 min) reached: transmission stopped.", "Límite de transmisión (3 min) alcanzado: la transmisión se detuvo.", "Limite d’émission (3 min) atteinte : l’émission s’est arrêtée."]),
    ("m_no_answer", [
        "{label} não respondeu. Pode estar desligada ou ocupada, ou ainda não ver o seu computador no directório: tente de novo dentro de um minuto.",
        "{label} didn't answer. It may be offline or busy, or it may not see your computer in the directory yet: try again in a minute.",
        "{label} no respondió. Puede estar desconectada u ocupada, o aún no ver su ordenador en el directorio: inténtelo de nuevo en un minuto.",
        "{label} n’a pas répondu. Elle est peut-être hors ligne ou occupée, ou ne voit pas encore votre ordinateur dans l’annuaire : réessayez dans une minute.",
    ]),
    ("m_declined", [
        "{label} recusou a ligação. Pode estar ocupada, não aceitar este tipo de estação ou ter terminado uma ligação há instantes: tente de novo dentro de um minuto.",
        "{label} refused the connection. It may be busy or not take this kind of station, or a connection to it ended a moment ago: try again in a minute.",
        "{label} rechazó la conexión. Puede estar ocupada, no aceptar este tipo de estación o haber terminado una conexión hace un momento: inténtelo de nuevo en un minuto.",
        "{label} a refusé la connexion. Elle est peut-être occupée, n’accepte pas ce type de station, ou une connexion vient de se terminer : réessayez dans une minute.",
    ]),
    ("m_ports_changed", [
        "O seu router muda as portas: o servidor do directório vê este computador na porta UDP {port}, e não na 5199. Algumas estações só respondem através de um proxy; se uma não responder, escolha «Proxy automático» em Definições → Ligação à Internet.",
        "Your router changes the ports: the directory server sees this computer on UDP port {port}, not 5199. Some stations answer only through a proxy; if one doesn't answer, choose “Automatic proxy” in Settings → Internet connection.",
        "Su router cambia los puertos: el servidor del directorio ve este ordenador en el puerto UDP {port}, y no en el 5199. Algunas estaciones solo responden a través de un proxy; si una no responde, elija «Proxy automático» en Ajustes → Conexión a Internet.",
        "Votre routeur change les ports : le serveur de l’annuaire voit cet ordinateur sur le port UDP {port}, et non sur le 5199. Certaines stations ne répondent qu’à travers un proxy ; si l’une ne répond pas, choisissez « Proxy automatique » dans Paramètres → Connexion Internet.",
    ]),
    ("m_lost", ["Perdeu-se o contacto com {callsign}.", "Lost contact with {callsign}.", "Se perdió el contacto con {callsign}.", "Contact perdu avec {callsign}."]),
    ("m_stations", ["Directório: {n} estações.", "Directory: {n} stations.", "Directorio: {n} estaciones.", "Annuaire : {n} stations."]),
    ("m_dir_error", ["Erro no directório: {detail}", "Directory error: {detail}", "Error en el directorio: {detail}", "Erreur d’annuaire : {detail}"]),
    ("m_login_refused", [
        "O directório recusou a entrada ({detail}). Confirme o indicativo e a password nas Definições; o indicativo tem de estar validado em echolink.org.",
        "The directory refused the login ({detail}). Check the callsign and password in Settings; the callsign must be validated at echolink.org.",
        "El directorio rechazó el acceso ({detail}). Compruebe el indicativo y la contraseña en Ajustes; el indicativo debe estar validado en echolink.org.",
        "L’annuaire a refusé la connexion ({detail}). Vérifiez l’indicatif et le mot de passe dans les Paramètres ; l’indicatif doit être validé sur echolink.org.",
    ]),
    ("m_stub", [
        "O directório só enviou {n} estações, a lista curta que dá quando a entrada não está validada. Confirme o indicativo e a password nas Definições.",
        "The directory sent only {n} stations, the short list it gives when the login isn't validated. Check the callsign and the password in Settings.",
        "El directorio solo envió {n} estaciones, la lista corta que da cuando el acceso no está validado. Compruebe el indicativo y la contraseña en Ajustes.",
        "L’annuaire n’a envoyé que {n} stations, la liste courte qu’il donne quand la connexion n’est pas validée. Vérifiez l’indicatif et le mot de passe dans Paramètres.",
    ]),
    ("m_stub_culprit", [
        "O directório só enviou {n} estações, a lista curta que dá quando a entrada não está validada. Mostra {callsign} no seu endereço {ip} sem número de nó: essa estação não está validada. Desligue o EchoLink nesse aparelho ou valide o indicativo em echolink.org.",
        "The directory sent only {n} stations, the short list it gives when the login isn't validated. It lists {callsign} at your IP {ip} with no node number, so that station isn't validated: turn off EchoLink on that device, or validate the callsign at echolink.org.",
        "El directorio solo envió {n} estaciones, la lista corta que da cuando el acceso no está validado. Muestra {callsign} en su IP {ip} sin número de nodo: esa estación no está validada. Apague EchoLink en ese aparato o valide el indicativo en echolink.org.",
        "L’annuaire n’a envoyé que {n} stations, la liste courte qu’il donne quand la connexion n’est pas validée. Il indique {callsign} à votre adresse IP {ip} sans numéro de nœud : cette station n’est pas validée. Éteignez EchoLink sur cet appareil ou validez l’indicatif sur echolink.org.",
    ]),
    ("m_proxy_lost", ["Perdeu-se a ligação ao proxy; a ligar de novo…", "Proxy connection lost; reconnecting…", "Se perdió la conexión con el proxy; reconectando…", "Connexion au proxy perdue ; reconnexion…"]),
    ("m_connect_first", ["Ligue-se a uma estação antes de falar.", "Connect to a station before talking.", "Conéctese a una estación antes de hablar.", "Connectez-vous à une station avant de parler."]),
    ("m_no_address", ["{callsign} não tem endereço no directório.", "{callsign} has no address in the directory.", "{callsign} no tiene dirección en el directorio.", "{callsign} n’a pas d’adresse dans l’annuaire."]),
    ("m_node_offline", ["O nó {node} não está ligado no directório.", "Node {node} isn't online in the directory.", "El nodo {node} no está conectado en el directorio.", "Le nœud {node} n’est pas en ligne dans l’annuaire."]),
    ("m_refreshing", ["A actualizar a lista de estações…", "Refreshing the station list…", "Actualizando la lista de estaciones…", "Actualisation de la liste des stations…"]),
    ("m_fav_not_saved", ["Não foi possível guardar os favoritos: {detail}", "Couldn't save the favorites: {detail}", "No se pudieron guardar los favoritos: {detail}", "Impossible d’enregistrer les favoris : {detail}"]),
    // start-up
    ("e_port_busy", [
        "A porta UDP {port} está ocupada. Feche o Qtel, o SvxLink ou outro programa EchoLink e abra de novo o LogBeamLink.",
        "UDP port {port} is in use. Close Qtel, SvxLink or any other EchoLink program and open LogBeamLink again.",
        "El puerto UDP {port} está ocupado. Cierre Qtel, SvxLink u otro programa EchoLink y abra de nuevo LogBeamLink.",
        "Le port UDP {port} est occupé. Fermez Qtel, SvxLink ou tout autre logiciel EchoLink puis rouvrez LogBeamLink.",
    ]),
    ("e_start", ["Não foi possível iniciar a estação: {detail}", "Couldn't start the station: {detail}", "No se pudo iniciar la estación: {detail}", "Impossible de démarrer la station : {detail}"]),
    ("e_settings", ["Não foi possível ler as definições: {detail}", "Couldn't read the settings: {detail}", "No se pudieron leer los ajustes: {detail}", "Impossible de lire les paramètres : {detail}"]),
    // settings
    ("s_title", ["Definições", "Settings", "Ajustes", "Paramètres"]),
    ("s_first", ["Bem-vindo ao LogBeamLink. Indique os dados da sua estação EchoLink.", "Welcome to LogBeamLink. Enter your EchoLink station's details.", "Bienvenido a LogBeamLink. Indique los datos de su estación EchoLink.", "Bienvenue dans LogBeamLink. Indiquez les données de votre station EchoLink."]),
    ("s_station", ["Estação", "Station", "Estación", "Station"]),
    ("s_call", ["Indicativo", "Callsign", "Indicativo", "Indicatif"]),
    ("s_call_hint", ["O seu indicativo pessoal, validado em echolink.org (sem -L nem -R).", "Your personal callsign, validated at echolink.org (no -L or -R).", "Su indicativo personal, validado en echolink.org (sin -L ni -R).", "Votre indicatif personnel, validé sur echolink.org (sans -L ni -R)."]),
    ("s_password", ["Password do EchoLink", "EchoLink password", "Contraseña de EchoLink", "Mot de passe EchoLink"]),
    ("s_name", ["Nome", "Name", "Nombre", "Nom"]),
    ("s_place", ["Localização (até 27 caracteres)", "Location (up to 27 characters)", "Ubicación (hasta 27 caracteres)", "Lieu (27 caractères au plus)"]),
    ("s_connection", ["Ligação à Internet", "Internet connection", "Conexión a Internet", "Connexion Internet"]),
    ("s_direct", ["Directa (portas UDP 5198 e 5199 abertas no router)", "Direct (UDP ports 5198 and 5199 open on the router)", "Directa (puertos UDP 5198 y 5199 abiertos en el router)", "Directe (ports UDP 5198 et 5199 ouverts sur le routeur)"]),
    ("s_proxy_auto", ["Proxy automático (o mais rápido)", "Automatic proxy (the fastest)", "Proxy automático (el más rápido)", "Proxy automatique (le plus rapide)"]),
    ("s_proxy_fixed", ["Proxy à escolha", "A proxy of your choice", "Proxy a elegir", "Proxy au choix"]),
    ("s_proxy_hint", ["Use um proxy com Starlink, rede móvel ou quando não puder abrir as portas.", "Use a proxy with Starlink, mobile internet, or when you can't open the ports.", "Use un proxy con Starlink, internet móvil o cuando no pueda abrir los puertos.", "Utilisez un proxy avec Starlink, l’internet mobile ou si vous ne pouvez pas ouvrir les ports."]),
    ("s_proxy_host", ["Proxy (endereço[:porta])", "Proxy (host[:port])", "Proxy (dirección[:puerto])", "Proxy (adresse[:port])"]),
    ("s_proxy_pw", ["Password do proxy (só para um proxy privado)", "Proxy password (private proxies only)", "Contraseña del proxy (solo para un proxy privado)", "Mot de passe du proxy (proxy privé seulement)"]),
    ("s_incoming", ["Aceitar chamadas quando estiver livre", "Accept calls when idle", "Aceptar llamadas cuando esté libre", "Accepter les appels quand la station est libre"]),
    ("s_sound", ["Som", "Sound", "Sonido", "Son"]),
    ("s_mic", ["Microfone", "Microphone", "Micrófono", "Micro"]),
    ("s_speaker", ["Altifalante", "Speaker", "Altavoz", "Haut-parleur"]),
    ("s_default_dev", ["Predefinido do sistema", "System default", "Predeterminado del sistema", "Par défaut du système"]),
    ("s_volume", ["Volume da recepção", "Receive volume", "Volumen de recepción", "Volume de réception"]),
    ("s_gain", ["Ganho do microfone", "Microphone gain", "Ganancia del micrófono", "Gain du micro"]),
    ("s_bass", ["Graves do microfone", "Microphone bass", "Graves del micrófono", "Graves du micro"]),
    ("s_treble", ["Agudos do microfone", "Microphone treble", "Agudos del micrófono", "Aigus du micro"]),
    ("s_tone_hint", [
        "Com 0 dB, o som do microfone fica como está. Um microfone que soe abafado melhora com mais agudos; um que soe fino, com mais graves. O resultado ouve-se no «Teste de áudio (ECHOTEST)».",
        "At 0 dB the microphone sounds as it is. A microphone that sounds muffled gets better with more treble; one that sounds thin, with more bass. The result can be heard in the “Audio test (ECHOTEST)”.",
        "Con 0 dB, el sonido del micrófono queda como está. Un micrófono que suene apagado mejora con más agudos; uno que suene fino, con más graves. El resultado se oye en la «Prueba de audio (ECHOTEST)».",
        "À 0 dB, le son du micro reste tel quel. Un micro qui sonne étouffé gagne à avoir plus d’aigus ; un micro qui sonne maigre, plus de graves. Le résultat s’entend dans le « Test audio (ECHOTEST) ».",
    ]),
    ("s_save", ["Guardar", "Save", "Guardar", "Enregistrer"]),
    ("s_cancel", ["Cancelar", "Cancel", "Cancelar", "Annuler"]),
    ("s_restart_note", ["Ao guardar, o LogBeamLink recomeça com as definições novas.", "When you save, LogBeamLink restarts with the new settings.", "Al guardar, LogBeamLink se reinicia con los ajustes nuevos.", "À l’enregistrement, LogBeamLink redémarre avec les nouveaux paramètres."]),
    ("v_call", ["Indique o seu indicativo.", "Enter your callsign.", "Indique su indicativo.", "Indiquez votre indicatif."]),
    ("v_password", ["Indique a password do EchoLink.", "Enter your EchoLink password.", "Indique su contraseña de EchoLink.", "Indiquez votre mot de passe EchoLink."]),
    ("v_proxy", ["Indique o endereço do proxy.", "Enter the proxy address.", "Indique la dirección del proxy.", "Indiquez l’adresse du proxy."]),
    ("v_save", ["Não foi possível guardar as definições: {detail}", "Couldn't save the settings: {detail}", "No se pudieron guardar los ajustes: {detail}", "Impossible d’enregistrer les paramètres : {detail}"]),
    // about
    ("ab_version", ["Versão", "Version", "Versión", "Version"]),
    ("ab_desc", ["Cliente para a rede EchoLink®, para o LogBeamOS e outros sistemas, Linux e Windows.", "Client for the EchoLink® network, for LogBeamOS and other systems, Linux and Windows.", "Cliente para la red EchoLink®, para LogBeamOS y otros sistemas, Linux y Windows.", "Client pour le réseau EchoLink®, pour LogBeamOS et d’autres systèmes, Linux et Windows."]),
    ("ab_dev", ["Desenvolvido por", "Developed by", "Desarrollado por", "Développé par"]),
    ("ab_countries", ["Prefixos dos países", "Country prefixes", "Prefijos de los países", "Préfixes des pays"]),
    ("ab_flags", ["Bandeiras", "Flags", "Banderas", "Drapeaux"]),
    ("ab_license", ["Licença", "Licence", "Licencia", "Licence"]),
    ("ab_mark", [
        "EchoLink® é uma marca registada da Synergenix Interactive, LLC. Este projecto não tem ligação à Synergenix nem é aprovado por ela.",
        "EchoLink® is a registered trademark of Synergenix Interactive, LLC. This project isn't affiliated with or endorsed by it.",
        "EchoLink® es una marca registrada de Synergenix Interactive, LLC. Este proyecto no está afiliado a ella ni cuenta con su aprobación.",
        "EchoLink® est une marque déposée de Synergenix Interactive, LLC. Ce projet n’y est pas affilié et n’est pas approuvé par elle.",
    ]),
    ("ab_close", ["Fechar", "Close", "Cerrar", "Fermer"]),
    // At the station, connected mark
    ("na_estacao", ["Na estação · {n}", "At the station · {n}", "En la estación · {n}", "Sur la station · {n}"]),
    ("na_dica", ["Clique para procurar o indicativo na lista", "Click to find the callsign in the list", "Haga clic para buscar el indicativo en la lista", "Cliquez pour chercher l’indicatif dans la liste"]),
    ("lig_marca", ["ligado", "connected", "conectado", "connecté"]),
    ("na_grupo", ["{n} nós", "{n} nodes", "{n} nodos", "{n} nœuds"]),
    ("na_nos", ["Nós", "Nodes", "Nodos", "Nœuds"]),
    ("about_engine", ["Motor original", "Original engine", "Motor original", "Moteur d’origine"]),
    // 0.1.0~rc4: navigation
    ("n_new", ["Novas", "New", "Nuevas", "Nouvelles"]),
    ("nav_world", ["Mundo", "World", "Mundo", "Monde"]),
    ("n_countries", ["Países", "Countries", "Países", "Pays"]),
    ("n_map", ["Mapa", "Map", "Mapa", "Carte"]),
    ("n_worked", ["Contactados", "Worked", "Contactados", "Contactés"]),
    ("n_alarms", ["Alarmes", "Alarms", "Alarmas", "Alarmes"]),
    ("n_agenda", ["Agenda", "Schedule", "Agenda", "Agenda"]),
    // new stations, alarms
    ("new_mark", ["nova", "new", "nueva", "nouvelle"]),
    ("new_count", [
        "{n} estações entraram no directório na última meia hora",
        "{n} stations came into the directory in the last half hour",
        "{n} estaciones entraron en el directorio en la última media hora",
        "{n} stations sont arrivées dans l’annuaire depuis une demi-heure",
    ]),
    ("t_alarm", [
        "Alarme: avisar quando a estação entra, sai, fica livre ou ocupada",
        "Alarm: tell when the station comes in, leaves, becomes free or busy",
        "Alarma: avisar cuando la estación entra, sale, queda libre u ocupada",
        "Alarme : prévenir quand la station arrive, part, devient libre ou occupée",
    ]),
    ("al_title", ["Alarme do LogBeamLink", "LogBeamLink alarm", "Alarma de LogBeamLink", "Alarme LogBeamLink"]),
    ("al_in", ["{callsign} entrou no directório.", "{callsign} came into the directory.", "{callsign} entró en el directorio.", "{callsign} est arrivé dans l’annuaire."]),
    ("al_out", ["{callsign} saiu do directório.", "{callsign} left the directory.", "{callsign} salió del directorio.", "{callsign} a quitté l’annuaire."]),
    ("al_free", ["{callsign} está livre.", "{callsign} is free.", "{callsign} está libre.", "{callsign} est libre."]),
    ("al_busy", ["{callsign} está ocupado.", "{callsign} is busy.", "{callsign} está ocupado.", "{callsign} est occupé."]),
    ("al_on", ["Alarme ligado para {callsign}.", "Alarm on for {callsign}.", "Alarma activada para {callsign}.", "Alarme activée pour {callsign}."]),
    ("al_off", ["Alarme desligado para {callsign}.", "Alarm off for {callsign}.", "Alarma desactivada para {callsign}.", "Alarme désactivée pour {callsign}."]),
    ("m_denied", [
        "Recusada a ligação de {callsign} (está na lista de recusa).",
        "Refused a connection from {callsign} (on the refusal list).",
        "Rechazada la conexión de {callsign} (está en la lista de rechazo).",
        "Connexion de {callsign} refusée (sur la liste de refus).",
    ]),
    // recording, quality, talk button
    ("b_rec_tip", [
        "Gravar o QSO num ficheiro WAV (pasta Música/LogBeamLink)",
        "Record the QSO to a WAV file (Music/LogBeamLink folder)",
        "Grabar el QSO en un archivo WAV (carpeta Música/LogBeamLink)",
        "Enregistrer le QSO dans un fichier WAV (dossier Musique/LogBeamLink)",
    ]),
    ("rec_start", ["A gravar o QSO em {file}.", "Recording the QSO to {file}.", "Grabando el QSO en {file}.", "Enregistrement du QSO dans {file}."]),
    ("rec_saved", ["Gravação guardada: {file} ({dur}).", "Recording saved: {file} ({dur}).", "Grabación guardada: {file} ({dur}).", "Enregistrement sauvegardé : {file} ({dur})."]),
    ("rec_error", ["Não foi possível gravar: {detail}", "Couldn't record: {detail}", "No se pudo grabar: {detail}", "Impossible d’enregistrer : {detail}"]),
    ("q_rx", ["perda {loss} % · jitter {jitter} ms", "loss {loss} % · jitter {jitter} ms", "pérdida {loss} % · jitter {jitter} ms", "perte {loss} % · gigue {jitter} ms"]),
    ("ptt_hint_toggle", ["clique · espaço", "click · space", "clic · espacio", "clic · espace"]),
    ("ptt_hint_vox", ["fale para transmitir", "speak to transmit", "hable para transmitir", "parlez pour émettre"]),
    // history to ADIF
    ("h_export", ["Exportar ADIF…", "Export ADIF…", "Exportar ADIF…", "Exporter en ADIF…"]),
    ("h_export_tip", [
        "Guardar o histórico num ficheiro ADIF, para qualquer programa de registo",
        "Save the history to an ADIF file, for any logging program",
        "Guardar el historial en un archivo ADIF, para cualquier programa de registro",
        "Enregistrer l’historique dans un fichier ADIF, pour tout logiciel de carnet de trafic",
    ]),
    ("h_exported", ["Exportados {n} QSO para {file}.", "Exported {n} QSOs to {file}.", "Exportados {n} QSO a {file}.", "{n} QSO exportés vers {file}."]),
    ("h_export_error", ["Não foi possível exportar: {detail}", "Couldn't export: {detail}", "No se pudo exportar: {detail}", "Impossible d’exporter : {detail}"]),
    // map
    ("map_tip", ["{flag} {country} · {n} estações", "{flag} {country} · {n} stations", "{flag} {country} · {n} estaciones", "{flag} {country} · {n} stations"]),
    ("map_hint", [
        "Clique num país para ver as suas estações. Para aproximar, use a roda do rato ou os botões; arraste para deslocar.",
        "Click a country to see its stations. To zoom, use the mouse wheel or the buttons; drag to move.",
        "Haga clic en un país para ver sus estaciones. Para acercar, use la rueda del ratón o los botones; arrastre para mover.",
        "Cliquez sur un pays pour voir ses stations. Pour zoomer, utilisez la molette ou les boutons ; faites glisser pour déplacer.",
    ]),
    ("map_zoom_in", ["Aproximar", "Zoom in", "Acercar", "Zoom avant"]),
    ("map_zoom_out", ["Afastar", "Zoom out", "Alejar", "Zoom arrière"]),
    ("map_zoom_all", ["Mapa inteiro", "Whole map", "Mapa completo", "Carte entière"]),
    ("map_l_stations", ["estações por país", "stations by country", "estaciones por país", "stations par pays"]),
    ("map_l_worked", ["país contactado", "country worked", "país contactado", "pays contacté"]),
    ("map_l_connected", ["estação ligada", "station connected", "estación conectada", "station connectée"]),
    ("map_l_me", ["a sua estação", "your station", "su estación", "votre station"]),
    // countries by continent
    ("pa_sum", ["{c} países no directório · {w} já contactados ✓", "{c} countries in the directory · {w} already worked ✓", "{c} países en el directorio · {w} ya contactados ✓", "{c} pays dans l’annuaire · {w} déjà contactés ✓"]),
    ("pa_unit", ["{c} países · {n} estações", "{c} countries · {n} stations", "{c} países · {n} estaciones", "{c} pays · {n} stations"]),
    ("pa_sum_worked", [
        "{c} países contactados · {n} ligações no histórico",
        "{c} countries worked · {n} connections in the history",
        "{c} países contactados · {n} conexiones en el historial",
        "{c} pays contactés · {n} connexions dans l’historique",
    ]),
    ("pa_unit_worked", ["{c} países · {n} ligações", "{c} countries · {n} connections", "{c} países · {n} conexiones", "{c} pays · {n} connexions"]),
    ("pa_qsos", ["ligações: {n} · desde {date}", "connections: {n} · since {date}", "conexiones: {n} · desde {date}", "connexions : {n} · depuis le {date}"]),
    ("pa_empty", ["Ainda não há países aqui.", "No countries here yet.", "Aún no hay países aquí.", "Pas encore de pays ici."]),
    ("pa_worked", ["Já contactado (no histórico)", "Already worked (in the history)", "Ya contactado (en el historial)", "Déjà contacté (dans l’historique)"]),
    ("pa_clear", ["Mostrar todos os países", "Show every country", "Mostrar todos los países", "Afficher tous les pays"]),
    ("pa_hint", [
        "Clique num país para ver as suas estações ou ligações",
        "Click a country to see its stations or connections",
        "Haga clic en un país para ver sus estaciones o conexiones",
        "Cliquez sur un pays pour voir ses stations ou connexions",
    ]),
    ("ct_EU", ["Europa", "Europe", "Europa", "Europe"]),
    ("ct_AF", ["África", "Africa", "África", "Afrique"]),
    ("ct_AS", ["Ásia", "Asia", "Asia", "Asie"]),
    ("ct_NA", ["América do Norte", "North America", "América del Norte", "Amérique du Nord"]),
    ("ct_SA", ["América do Sul", "South America", "América del Sur", "Amérique du Sud"]),
    ("ct_OC", ["Oceânia", "Oceania", "Oceanía", "Océanie"]),
    ("ct_AN", ["Antárctida", "Antarctica", "Antártida", "Antarctique"]),
    // agenda
    ("d_0", ["Seg", "Mon", "Lun", "Lun"]),
    ("d_1", ["Ter", "Tue", "Mar", "Mar"]),
    ("d_2", ["Qua", "Wed", "Mié", "Mer"]),
    ("d_3", ["Qui", "Thu", "Jue", "Jeu"]),
    ("d_4", ["Sex", "Fri", "Vie", "Ven"]),
    ("d_5", ["Sáb", "Sat", "Sáb", "Sam"]),
    ("d_6", ["Dom", "Sun", "Dom", "Dim"]),
    ("ag_title", ["Agenda", "Schedule", "Agenda", "Agenda"]),
    ("ag_new", ["Nova rede", "New net", "Nueva net", "Nouveau net"]),
    ("ag_edit", ["Alterar a rede", "Edit the net", "Modificar la net", "Modifier le net"]),
    ("ag_delete", ["Apagar", "Delete", "Eliminar", "Supprimer"]),
    ("ag_delete_q", ["Apagar a rede «{name}» da agenda?", "Delete the net “{name}” from the schedule?", "¿Eliminar la net «{name}» de la agenda?", "Supprimer le net « {name} » de l’agenda ?"]),
    ("ag_note", [
        "Redes a horas fixas: o LogBeamLink avisa antes e quando começam. As horas são em UTC.",
        "Nets at fixed times: LogBeamLink tells you before and when they start. Times are in UTC.",
        "Nets a horas fijas: LogBeamLink avisa antes y cuando empiezan. Las horas son en UTC.",
        "Nets à heure fixe : LogBeamLink prévient avant et au début. Les heures sont en UTC.",
    ]),
    ("ag_empty", [
        "Ainda não há redes na agenda. Use «Nova rede» para juntar uma.",
        "No nets yet. Use “New net” to add one.",
        "Aún no hay nets en la agenda. Use «Nueva net» para añadir una.",
        "Pas encore de nets. Utilisez « Nouveau net » pour en ajouter un.",
    ]),
    ("ag_row", ["{target} · {days} · {hhmm} UTC · {notice}", "{target} · {days} · {hhmm} UTC · {notice}", "{target} · {days} · {hhmm} UTC · {notice}", "{target} · {days} · {hhmm} UTC · {notice}"]),
    ("ag_notice_min", ["aviso {min} min antes", "notice {min} min before", "aviso {min} min antes", "alerte {min} min avant"]),
    ("ag_notice_none", ["aviso só no início", "notice only at the start", "aviso solo al empezar", "alerte seulement au début"]),
    ("ag_next", ["Próxima: {when}", "Next: {when}", "Próxima: {when}", "Prochain : {when}"]),
    ("ag_no_days", ["Sem dias marcados", "No days set", "Sin días marcados", "Aucun jour choisi"]),
    ("ag_every_day", ["Todos os dias", "Every day", "Todos los días", "Tous les jours"]),
    ("ag_name", ["Nome", "Name", "Nombre", "Nom"]),
    ("ag_name_ph", ["Por exemplo: Rede de domingo", "For example: Sunday net", "Por ejemplo: Net del domingo", "Par exemple : Net du dimanche"]),
    ("ag_target", ["Nó ou indicativo", "Node or callsign", "Nodo o indicativo", "Nœud ou indicatif"]),
    ("ag_target_ph", ["9999, CT1ABC-R ou *CONFERÊNCIA*", "9999, CT1ABC-R or *CONFERENCE*", "9999, CT1ABC-R o *CONFERENCIA*", "9999, CT1ABC-R ou *CONFÉRENCE*"]),
    ("ag_days", ["Dias", "Days", "Días", "Jours"]),
    ("ag_time", ["Hora (UTC)", "Time (UTC)", "Hora (UTC)", "Heure (UTC)"]),
    ("ag_notice", ["Aviso (minutos antes)", "Notice (minutes before)", "Aviso (minutos antes)", "Alerte (minutes avant)"]),
    ("ag_v_name", ["Indique o nome.", "Enter a name.", "Indique el nombre.", "Indiquez le nom."]),
    ("ag_v_target", ["Indique o nó ou o indicativo.", "Enter the node or callsign.", "Indique el nodo o el indicativo.", "Indiquez le nœud ou l’indicatif."]),
    ("ag_v_days", ["Escolha pelo menos um dia.", "Choose at least one day.", "Elija al menos un día.", "Choisissez au moins un jour."]),
    ("ag_v_time", ["Indique a hora em UTC, de 00:00 a 23:59.", "Enter the time in UTC, 00:00 to 23:59.", "Indique la hora en UTC, de 00:00 a 23:59.", "Indiquez l’heure en UTC, de 00:00 à 23:59."]),
    ("ag_soon", ["«{name}» começa dentro de {min} min ({target}).", "“{name}” starts in {min} min ({target}).", "«{name}» empieza dentro de {min} min ({target}).", "« {name} » commence dans {min} min ({target})."]),
    ("ag_now", [
        "«{name}» começa agora ({target}): pode ligar na Agenda.",
        "“{name}” starts now ({target}): connect from the Schedule.",
        "«{name}» empieza ahora ({target}): puede conectar desde la Agenda.",
        "« {name} » commence maintenant ({target}) : connectez-vous depuis l’Agenda.",
    ]),
    ("ag_hint", ["As horas da agenda são em UTC", "Schedule times are in UTC", "Las horas de la agenda son en UTC", "Les heures de l’agenda sont en UTC"]),
    // settings, new tabs and fields
    ("s_info", ["Texto de informação", "Info text", "Texto de información", "Texte d’information"]),
    ("s_info_hint", [
        "O que as outras estações vêem quando se ligam. Vazio: o nome e a localização.",
        "What other stations see when they connect. Empty: your name and location.",
        "Lo que ven las otras estaciones cuando se conectan. Vacío: el nombre y la ubicación.",
        "Ce que voient les autres stations quand elles se connectent. Vide : le nom et le lieu.",
    ]),
    ("s_adif_band", ["Banda no ADIF", "ADIF band", "Banda en el ADIF", "Bande dans l’ADIF"]),
    ("s_adif_mode", ["Modo no ADIF", "ADIF mode", "Modo en el ADIF", "Mode dans l’ADIF"]),
    ("s_adif_hint", [
        "Opcional. Um QSO pelo EchoLink não tem banda nem modo, mas alguns programas de registo não importam QSO sem eles. Só são usados em «Exportar ADIF…», no histórico.",
        "Optional. An EchoLink QSO has no band and no mode, but some logging programs won't import QSOs without them. Only used by “Export ADIF…”, in the history.",
        "Opcional. Un QSO por EchoLink no tiene banda ni modo, pero algunos programas de registro no importan QSO sin ellos. Solo se usan en «Exportar ADIF…», en el historial.",
        "Facultatif. Un QSO par EchoLink n’a ni bande ni mode, mais certains logiciels de trafic n’importent pas de QSO sans eux. Utilisés seulement par « Exporter en ADIF… », dans l’historique.",
    ]),
    ("s_noise", ["Redução de ruído", "Noise reduction", "Reducción de ruido", "Réduction du bruit"]),
    ("s_noise_hint", [
        "Limpa o ruído de fundo do que recebe e do seu microfone (RNNoise). Funciona com o som a 48 kHz.",
        "Cleans the background noise from what you receive and from your microphone (RNNoise). Works with sound at 48 kHz.",
        "Limpia el ruido de fondo de lo que recibe y de su micrófono (RNNoise). Funciona con el sonido a 48 kHz.",
        "Nettoie le bruit de fond de la réception et de votre micro (RNNoise). Fonctionne avec le son à 48 kHz.",
    ]),
    ("s_level", ["Nivelar o volume", "Level the volume", "Nivelar el volumen", "Niveler le volume"]),
    ("s_level_hint", [
        "Cada estação ouve-se com o mesmo volume, forte ou fraca.",
        "Every station sounds about as loud, strong or weak.",
        "Cada estación se oye con el mismo volumen, fuerte o débil.",
        "Chaque station s’entend au même volume, forte ou faible.",
    ]),
    ("s_tones", ["Sons (ligar, desligar, alarmes, agenda)", "Tones (connect, disconnect, alarms, schedule)", "Sonidos (conectar, desconectar, alarmas, agenda)", "Sons (connexion, déconnexion, alarmes, agenda)"]),
    ("s_end_tone", ["Som quando a outra estação acaba de falar", "Tone when the other station stops talking", "Sonido cuando la otra estación termina de hablar", "Son quand l’autre station a fini de parler"]),
    ("s_tx", ["Transmissão", "Transmit", "Transmisión", "Émission"]),
    ("s_ptt", ["Para transmitir", "To transmit", "Para transmitir", "Pour émettre"]),
    ("s_ptt_hold", ["Manter carregado o botão ou o espaço", "Hold the button or the Space bar", "Mantener pulsado el botón o el espacio", "Maintenir le bouton ou la barre d’espace"]),
    ("s_ptt_toggle", ["Carregar uma vez para começar e outra para acabar", "Press once to start and again to stop", "Pulsar una vez para empezar y otra para terminar", "Appuyer une fois pour commencer, une autre pour finir"]),
    ("s_ptt_vox", ["VOX: a voz liga a transmissão", "VOX: your voice starts transmitting", "VOX: la voz activa la transmisión", "VOX : la voix déclenche l’émission"]),
    ("s_ptt_hint", [
        "O limite de 3 minutos por transmissão mantém-se em todos os modos.",
        "The 3-minute limit per transmission applies in every mode.",
        "El límite de 3 minutos por transmisión se mantiene en todos los modos.",
        "La limite de 3 minutes par émission s’applique dans tous les modes.",
    ]),
    ("s_vox_level", ["Nível do VOX", "VOX level", "Nivel del VOX", "Seuil du VOX"]),
    ("s_vox_mic", ["Microfone agora", "Microphone now", "Micrófono ahora", "Micro en ce moment"]),
    ("s_vox_meter", [
        "O nível do microfone: o VOX transmite quando passa o nível acima",
        "The microphone level: VOX transmits when it goes over the level above",
        "El nivel del micrófono: el VOX transmite cuando supera el nivel de arriba",
        "Le niveau du micro : le VOX émet quand il dépasse le seuil ci-dessus",
    ]),
    ("s_vox_hang", ["Espera depois da voz", "Hang time", "Espera tras la voz", "Maintien après la voix"]),
    ("s_vox_hint", [
        "O VOX não transmite enquanto recebe. Com altifalante, use auscultadores ou baixe o volume, para o som recebido não ligar o VOX.",
        "VOX doesn't transmit while receiving. With a speaker, use headphones or lower the volume, so the received sound doesn't trigger VOX.",
        "El VOX no transmite mientras recibe. Con altavoz, use auriculares o baje el volumen, para que el sonido recibido no active el VOX.",
        "Le VOX n’émet pas pendant la réception. Avec un haut-parleur, utilisez un casque ou baissez le volume, pour que le son reçu ne déclenche pas le VOX.",
    ]),
    ("s_seconds", ["{s} s", "{s} s", "{s} s", "{s} s"]),
    ("s_lists", ["Alarmes e recusa", "Alarms and refusal", "Alarmas y rechazo", "Alarmes et refus"]),
    ("s_alarms", ["Alarmes", "Alarms", "Alarmas", "Alarmes"]),
    ("s_alarms_hint", [
        "Um indicativo por linha. O LogBeamLink avisa quando a estação entra, sai, fica livre ou ocupada. O sino da lista também liga e desliga o alarme.",
        "One callsign per line. LogBeamLink tells you when the station comes in, leaves, becomes free or busy. The bell in the list also turns the alarm on and off.",
        "Un indicativo por línea. LogBeamLink avisa cuando la estación entra, sale, queda libre u ocupada. La campana de la lista también activa y desactiva la alarma.",
        "Un indicatif par ligne. LogBeamLink prévient quand la station arrive, part, devient libre ou occupée. La cloche de la liste active et désactive aussi l’alarme.",
    ]),
    ("s_refuse", ["Recusar ligações de", "Refuse connections from", "Rechazar conexiones de", "Refuser les connexions de"]),
    ("s_refuse_hint", [
        "Um indicativo por linha, ou o código de um país (PT, ES, FR…) para recusar as suas estações. Quem estiver na lista recebe a resposta de ocupado.",
        "One callsign per line, or a country code (PT, ES, FR…) to refuse its stations. Those on the list get the busy answer.",
        "Un indicativo por línea, o el código de un país (PT, ES, FR…) para rechazar sus estaciones. Quien esté en la lista recibe la respuesta de ocupado.",
        "Un indicatif par ligne, ou le code d’un pays (PT, ES, FR…) pour refuser ses stations. Les stations de la liste reçoivent la réponse « occupé ».",
    ]),
    // Settings → System
    ("s_system", ["Sistema", "System", "Sistema", "Système"]),
    ("s_notify", [
        "Notificações no ecrã (alarmes, chamadas, mensagens, agenda)",
        "On-screen notifications (alarms, calls, messages, schedule)",
        "Notificaciones en pantalla (alarmas, llamadas, mensajes, agenda)",
        "Notifications à l’écran (alarmes, appels, messages, agenda)",
    ]),
    ("s_notify_hint", [
        "Desligadas, o LogBeamLink deixa de mostrar avisos no ecrã; os sons mantêm-se, se estiverem ligados.",
        "When off, LogBeamLink shows no more notices on the screen; the tones stay, if they are on.",
        "Desactivadas, LogBeamLink deja de mostrar avisos en pantalla; los sonidos se mantienen, si están activados.",
        "Désactivées, LogBeamLink n’affiche plus d’avis à l’écran ; les sons restent, s’ils sont activés.",
    ]),
    ("s_updates", ["Procurar versões novas ao abrir", "Look for new versions when opening", "Buscar versiones nuevas al abrir", "Rechercher les nouvelles versions à l’ouverture"]),
    ("s_updates_hint", [
        "Ao abrir, o LogBeamLink lê o ficheiro da versão em logbeam.org e avisa se houver uma versão nova. Só envia o nome e a versão do programa.",
        "When it opens, LogBeamLink reads the version file on logbeam.org and tells you if there is a new version. It sends only the program’s name and version.",
        "Al abrir, LogBeamLink lee el archivo de la versión en logbeam.org y avisa si hay una versión nueva. Solo envía el nombre y la versión del programa.",
        "À l’ouverture, LogBeamLink lit le fichier de version sur logbeam.org et prévient s’il y a une nouvelle version. Il n’envoie que le nom et la version du programme.",
    ]),
    // the version check
    ("up_title", ["Versão nova do LogBeamLink", "New version of LogBeamLink", "Nueva versión de LogBeamLink", "Nouvelle version de LogBeamLink"]),
    ("up_new", [
        "Há uma versão nova do LogBeamLink: {new}. Esta é a {old}.",
        "A new version of LogBeamLink is out: {new}. This one is {old}.",
        "Hay una versión nueva de LogBeamLink: {new}. Esta es la {old}.",
        "Une nouvelle version de LogBeamLink est disponible : {new}. Celle-ci est la {old}.",
    ]),
    ("up_how_os", ["Para a instalar, abra o «Actualizar LogBeamOS».", "To install it, open “Update LogBeamOS”.", "Para instalarla, abra «Actualizar LogBeamOS».", "Pour l’installer, ouvrez « Mettre à jour LogBeamOS »."]),
    ("up_how_deb", [
        "Para a instalar, descarregue o pacote .deb novo na página do LogBeamLink e abra-o.",
        "To install it, download the new .deb package from the LogBeamLink page and open it.",
        "Para instalarla, descargue el paquete .deb nuevo en la página de LogBeamLink y ábralo.",
        "Pour l’installer, téléchargez le nouveau paquet .deb sur la page de LogBeamLink et ouvrez-le.",
    ]),
    ("up_how_rpm", [
        "Para a instalar, descarregue o .rpm novo na página do LogBeamLink e instale-o com o dnf (Fedora) ou o zypper (openSUSE), como da primeira vez.",
        "To install it, download the new .rpm from the LogBeamLink page and install it with dnf (Fedora) or zypper (openSUSE), as the first time.",
        "Para instalarla, descargue el .rpm nuevo en la página de LogBeamLink e instálelo con dnf (Fedora) o zypper (openSUSE), como la primera vez.",
        "Pour l’installer, téléchargez le nouveau .rpm sur la page de LogBeamLink et installez-le avec dnf (Fedora) ou zypper (openSUSE), comme la première fois.",
    ]),
    ("up_how_aur", [
        "Para a instalar, execute «git pull && makepkg -si» na pasta do logbeamlink-arch, como da primeira vez.",
        "To install it, run “git pull && makepkg -si” in the logbeamlink-arch folder, as the first time.",
        "Para instalarla, ejecute «git pull && makepkg -si» en la carpeta de logbeamlink-arch, como la primera vez.",
        "Pour l’installer, lancez « git pull && makepkg -si » dans le dossier logbeamlink-arch, comme la première fois.",
    ]),
    ("up_how_win", [
        "Para a instalar, descarregue o instalador novo na página do LogBeamLink e abra-o.",
        "To install it, download the new installer from the LogBeamLink page and open it.",
        "Para instalarla, descargue el instalador nuevo en la página de LogBeamLink y ábralo.",
        "Pour l’installer, téléchargez le nouvel installateur sur la page de LogBeamLink et ouvrez-le.",
    ]),
    ("up_how_src", [
        "Para a instalar, construa-a a partir do código novo, como da primeira vez.",
        "To install it, build it from the new code, as the first time.",
        "Para instalarla, compílela a partir del código nuevo, como la primera vez.",
        "Pour l’installer, compilez-la à partir du nouveau code, comme la première fois.",
    ]),
    ("up_page", ["Abrir a página", "Open the page", "Abrir la página", "Ouvrir la page"]),
    // the network test (Settings → System, the installation, the opening)
    ("s_net", ["Teste de rede", "Network test", "Prueba de red", "Test du réseau"]),
    ("s_net_button", ["Testar a rede agora", "Test the network now", "Probar la red ahora", "Tester le réseau maintenant"]),
    ("s_net_hint", [
        "Pede ao servidor do EchoLink que envie um pacote para as portas UDP 5198 e 5199 deste computador: mostra se as outras estações chegam cá directamente ou se é preciso um proxy. Também é feito na instalação.",
        "Asks the EchoLink server to send a packet to UDP ports 5198 and 5199 of this computer: it shows whether other stations reach it directly or a proxy is needed. It is also done when installing.",
        "Pide al servidor de EchoLink que envíe un paquete a los puertos UDP 5198 y 5199 de este ordenador: muestra si las otras estaciones llegan directamente o si hace falta un proxy. También se hace en la instalación.",
        "Demande au serveur EchoLink d’envoyer un paquet aux ports UDP 5198 et 5199 de cet ordinateur : il montre si les autres stations l’atteignent directement ou s’il faut un proxy. Il est aussi fait à l’installation.",
    ]),
    ("nt_testing", ["A testar a rede…", "Testing the network…", "Probando la red…", "Test du réseau en cours…"]),
    ("nt_testing_start", [
        "A testar a rede antes de ligar (portas UDP 5198 e 5199)…",
        "Testing the network before connecting (UDP ports 5198 and 5199)…",
        "Probando la red antes de conectar (puertos UDP 5198 y 5199)…",
        "Test du réseau avant la connexion (ports UDP 5198 et 5199)…",
    ]),
    ("nt_direct", [
        "As portas UDP 5198 e 5199 recebem ligações da Internet: a ligação directa funciona.",
        "UDP ports 5198 and 5199 receive connections from the Internet: the direct connection works.",
        "Los puertos UDP 5198 y 5199 reciben conexiones de Internet: la conexión directa funciona.",
        "Les ports UDP 5198 et 5199 reçoivent les connexions d’Internet : la connexion directe fonctionne.",
    ]),
    ("nt_direct_possible", [
        "Se quiser, pode passar à ligação directa no separador «Ligação à Internet».",
        "If you like, you can switch to the direct connection in the “Internet connection” tab.",
        "Si lo desea, puede pasar a la conexión directa en la pestaña «Conexión a Internet».",
        "Si vous le souhaitez, vous pouvez passer à la connexion directe dans l’onglet « Connexion Internet ».",
    ]),
    ("nt_blocked_both", [
        "As portas UDP 5198 e 5199 não receberam o teste: as outras estações não chegam a este computador directamente (router sem as portas encaminhadas, firewall, Starlink ou internet móvel).",
        "UDP ports 5198 and 5199 did not receive the test: other stations don’t reach this computer directly (a router without the ports forwarded, a firewall, Starlink or mobile Internet).",
        "Los puertos UDP 5198 y 5199 no recibieron la prueba: las otras estaciones no llegan directamente a este ordenador (router sin los puertos redirigidos, cortafuegos, Starlink o internet móvil).",
        "Les ports UDP 5198 et 5199 n’ont pas reçu le test : les autres stations n’atteignent pas cet ordinateur directement (routeur sans redirection des ports, pare-feu, Starlink ou Internet mobile).",
    ]),
    ("nt_blocked_one", [
        "A porta UDP {port} não recebeu o teste: as outras estações não chegam a este computador directamente (router sem a porta encaminhada, firewall, Starlink ou internet móvel).",
        "UDP port {port} did not receive the test: other stations don’t reach this computer directly (a router without the port forwarded, a firewall, Starlink or mobile Internet).",
        "El puerto UDP {port} no recibió la prueba: las otras estaciones no llegan directamente a este ordenador (router sin el puerto redirigido, cortafuegos, Starlink o internet móvil).",
        "Le port UDP {port} n’a pas reçu le test : les autres stations n’atteignent pas cet ordinateur directement (routeur sans redirection du port, pare-feu, Starlink ou Internet mobile).",
    ]),
    ("nt_proxy_on", [
        "Foi ligado o proxy automático; pode mudá-lo em Definições → Ligação à Internet.",
        "The automatic proxy was turned on; you can change it in Settings → Internet connection.",
        "Se activó el proxy automático; puede cambiarlo en Ajustes → Conexión a Internet.",
        "Le proxy automatique a été activé ; vous pouvez le changer dans Paramètres → Connexion Internet.",
    ]),
    ("nt_proxy_chosen", [
        "Foi escolhido o proxy automático no separador «Ligação à Internet»; guarde para o aplicar.",
        "The automatic proxy was chosen in the “Internet connection” tab; save to apply it.",
        "Se eligió el proxy automático en la pestaña «Conexión a Internet»; guarde para aplicarlo.",
        "Le proxy automatique a été choisi dans l’onglet « Connexion Internet » ; enregistrez pour l’appliquer.",
    ]),
    ("nt_proxy_kept", ["O proxy escolhido mantém-se.", "The chosen proxy stays.", "El proxy elegido se mantiene.", "Le proxy choisi est conservé."]),
    ("nt_busy_self", [
        "As portas UDP 5198 e 5199 estão em uso pela ligação directa do LogBeamLink. Ao guardar, o LogBeamLink recomeça e faz o teste antes de se ligar.",
        "UDP ports 5198 and 5199 are in use by LogBeamLink’s direct connection. When you save, LogBeamLink starts again and does the test before connecting.",
        "Los puertos UDP 5198 y 5199 están en uso por la conexión directa de LogBeamLink. Al guardar, LogBeamLink se reinicia y hace la prueba antes de conectarse.",
        "Les ports UDP 5198 et 5199 sont utilisés par la connexion directe de LogBeamLink. À l’enregistrement, LogBeamLink redémarre et fait le test avant de se connecter.",
    ]),
    ("nt_busy", [
        "As portas UDP 5198 e 5199 estão em uso por outro programa (outro programa de EchoLink?). Feche-o e tente de novo.",
        "UDP ports 5198 and 5199 are in use by another program (another EchoLink program?). Close it and try again.",
        "Los puertos UDP 5198 y 5199 están en uso por otro programa (¿otro programa de EchoLink?). Ciérrelo e inténtelo de nuevo.",
        "Les ports UDP 5198 et 5199 sont utilisés par un autre programme (un autre programme EchoLink ?). Fermez-le et réessayez.",
    ]),
    ("nt_no_net", [
        "Não foi possível falar com o servidor do EchoLink (sem Internet?); o teste não foi feito.",
        "Could not reach the EchoLink server (no Internet?); the test was not done.",
        "No se pudo contactar con el servidor de EchoLink (¿sin Internet?); la prueba no se hizo.",
        "Impossible de joindre le serveur EchoLink (pas d’Internet ?) ; le test n’a pas été fait.",
    ]),
    ("nt_no_service", [
        "O servidor do EchoLink não fez o teste desta vez; tente mais tarde.",
        "The EchoLink server did not do the test this time; try again later.",
        "El servidor de EchoLink no hizo la prueba esta vez; inténtelo más tarde.",
        "Le serveur EchoLink n’a pas fait le test cette fois ; réessayez plus tard.",
    ]),
    ("nt_continue", ["Continuar", "Continue", "Continuar", "Continuer"]),
    // Call CQ (1.3.0)
    ("b_cq", ["Chamar CQ", "Call CQ", "Llamar CQ", "Appel CQ"]),
    ("b_cq_stop", ["Parar CQ · {time}", "Stop CQ · {time}", "Parar CQ · {time}", "Arrêter CQ · {time}"]),
    ("b_cq_tip", [
        "Pedir ao servidor do EchoLink um contacto com uma estação que também esteja a chamar CQ",
        "Ask the EchoLink server for a contact with a station that is calling CQ too",
        "Pedir al servidor de EchoLink un contacto con una estación que también esté llamando CQ",
        "Demander au serveur EchoLink un contact avec une station qui lance aussi appel CQ",
    ]),
    ("cq_title", ["Chamar CQ", "Call CQ", "Llamar CQ", "Appel CQ"]),
    ("cq_intro", [
        "O servidor do EchoLink junta duas estações que estejam a chamar CQ e que se aceitem uma à outra. Quando aparece uma, o LogBeamLink liga-se a ela. A chamada é feita em www.echolink.org, com o seu indicativo e a sua password.",
        "The EchoLink server pairs two stations that are calling CQ and accept each other. When one turns up, LogBeamLink connects to it. The call is made on www.echolink.org, with your callsign and password.",
        "El servidor de EchoLink une dos estaciones que estén llamando CQ y que se acepten mutuamente. Cuando aparece una, LogBeamLink se conecta a ella. La llamada se hace en www.echolink.org, con su indicativo y su contraseña.",
        "Le serveur EchoLink réunit deux stations qui lancent appel CQ et qui s’acceptent l’une l’autre. Quand une station se présente, LogBeamLink s’y connecte. L’appel se fait sur www.echolink.org, avec votre indicatif et votre mot de passe.",
    ]),
    ("cq_languages", ["Línguas aceites", "Languages accepted", "Idiomas aceptados", "Langues acceptées"]),
    ("cq_types", ["Tipos de estação aceites", "Station types accepted", "Tipos de estación aceptados", "Types de station acceptés"]),
    ("cq_countries", ["Países aceites", "Countries accepted", "Países aceptados", "Pays acceptés"]),
    ("cq_any", ["Qualquer país", "Any country", "Cualquier país", "N’importe quel pays"]),
    ("cq_search_country", ["Procurar país", "Search country", "Buscar país", "Chercher un pays"]),
    ("cq_refuse", ["Recusar", "Refuse", "Rechazar", "Refuser"]),
    ("cq_last", ["Últimos contactos a recusar", "Last contacts to refuse", "Últimos contactos a rechazar", "Derniers contacts à refuser"]),
    ("cq_refuse_hint", [
        "Também são recusados os indicativos da lista de recusa (Definições → Alarmes e recusa).",
        "The callsigns of the refusal list are refused too (Settings → Alarms and refusal).",
        "También se rechazan los indicativos de la lista de rechazo (Ajustes → Alarmas y rechazo).",
        "Les indicatifs de la liste de refus sont aussi refusés (Paramètres → Alarmes et refus).",
    ]),
    ("cq_start", ["Chamar CQ", "Call CQ", "Llamar CQ", "Lancer l’appel CQ"]),
    ("cq_need_language", ["Escolha pelo menos uma língua.", "Please choose at least one language.", "Elija al menos un idioma.", "Choisissez au moins une langue."]),
    ("cq_need_type", [
        "Escolha pelo menos um tipo de estação.",
        "Please choose at least one station type.",
        "Elija al menos un tipo de estación.",
        "Choisissez au moins un type de station.",
    ]),
    ("cq_calling", [
        "A chamar CQ. O servidor do EchoLink é consultado de 15 em 15 segundos.",
        "Calling CQ. The EchoLink server is asked every 15 seconds.",
        "Llamando CQ. Se consulta el servidor de EchoLink cada 15 segundos.",
        "Appel CQ en cours. Le serveur EchoLink est interrogé toutes les 15 secondes.",
    ]),
    ("cq_failed", [
        "Não foi possível chamar CQ ({detail}). Tente mais tarde.",
        "There was a problem calling CQ ({detail}); please try again later.",
        "No se pudo llamar CQ ({detail}). Inténtelo más tarde.",
        "Impossible de lancer l’appel CQ ({detail}). Réessayez plus tard.",
    ]),
    ("cq_answer", ["Respondeu ao CQ: {callsign}.", "Answer to the CQ: {callsign}.", "Respuesta al CQ: {callsign}.", "Réponse à l’appel CQ : {callsign}."]),
    ("cq_ended", [
        "A chamada CQ terminou no servidor, sem resposta.",
        "The CQ call ended on the server, with no answer.",
        "La llamada CQ terminó en el servidor, sin respuesta.",
        "L’appel CQ s’est terminé sur le serveur, sans réponse.",
    ]),
    ("cq_error", ["A chamada CQ parou: {detail}", "The CQ call stopped: {detail}", "La llamada CQ se detuvo: {detail}", "L’appel CQ s’est arrêté : {detail}"]),
    ("cq_stopped", ["Chamada CQ cancelada.", "CQ call cancelled.", "Llamada CQ cancelada.", "Appel CQ annulé."]),
    ("cq_busy", [
        "Chamada CQ cancelada: há uma ligação em curso.",
        "CQ call cancelled: a connection is under way.",
        "Llamada CQ cancelada: hay una conexión en curso.",
        "Appel CQ annulé : une connexion est en cours.",
    ]),
];

/// The session's language: 0 pt, 1 en, 2 es, 3 fr. The environment first (Linux); without it (Windows), the
/// language GLib reads from the system.
pub fn lingua() -> usize {
    static L: OnceLock<usize> = OnceLock::new();
    *L.get_or_init(|| {
        let vars = ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"].map(|var| std::env::var(var).unwrap_or_default());
        let sistema = gtk::glib::language_names().into_iter().map(|n| n.to_string());
        for v in vars.into_iter().chain(sistema) {
            let v = v.split(':').next().unwrap_or("").trim();
            if v.is_empty() || v == "C" || v.starts_with("C.") || v == "POSIX" {
                continue;
            }
            return codigo(v);
        }
        1
    })
}

fn codigo(v: &str) -> usize {
    match v.get(..2) {
        Some("pt") => 0,
        Some("es") => 2,
        Some("fr") => 3,
        _ => 1,
    }
}

fn indice() -> &'static HashMap<&'static str, usize> {
    static I: OnceLock<HashMap<&'static str, usize>> = OnceLock::new();
    I.get_or_init(|| TEXTOS.iter().enumerate().map(|(i, (k, _))| (*k, i)).collect())
}

/// The text of `key` in the session's language (the key itself if it does not exist, so that a mistake shows).
pub fn t(key: &str) -> &'static str {
    match indice().get(key) {
        Some(&i) => TEXTOS[i].1[lingua()],
        None => Box::leak(key.to_string().into_boxed_str()),
    }
}

/// t() with {name} replaced by the values.
pub fn tf(key: &str, valores: &[(&str, &str)]) -> String {
    let mut s = t(key).to_string();
    for (k, v) in valores {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

/// A message of the engine in the session's language.
pub fn msg(m: &Msg) -> String {
    m.fill(t(m.key()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use echolink::msg::Why;

    fn marcas(s: &str) -> Vec<String> {
        let mut v: Vec<String> = s.split('{').skip(1).filter_map(|p| p.split_once('}').map(|(k, _)| k.to_string())).collect();
        v.sort();
        v
    }

    #[test]
    fn keys_once_texts_filled_same_marks() {
        let mut vistos = std::collections::HashSet::new();
        for (k, l) in TEXTOS {
            assert!(vistos.insert(*k), "chave repetida: {k}");
            for t in l {
                assert!(!t.trim().is_empty(), "texto vazio: {k}");
                assert_eq!(marcas(t), marcas(l[1]), "marcas diferentes em {k}: {t}");
            }
        }
    }

    #[test]
    fn every_engine_message_has_texts() {
        let todas = [
            Msg::Audio(String::new()),
            Msg::AudioError(String::new()),
            Msg::Calling { label: String::new(), ip: String::new() },
            Msg::ChatNotSent,
            Msg::Disconnected(Why::Quit),
            Msg::Disconnected(Why::Switching),
            Msg::Disconnected(Why::ByUser),
            Msg::PeerDisconnected,
            Msg::Incoming { callsign: String::new(), ip: String::new() },
            Msg::Refused { callsign: String::new() },
            Msg::Denied { callsign: String::new() },
            Msg::Connected { callsign: String::new() },
            Msg::TxLimit,
            Msg::NoAnswer { label: String::new() },
            Msg::Declined { label: String::new() },
            Msg::PortsChanged { port: 0 },
            Msg::LostContact { callsign: String::new() },
            Msg::Stations(0),
            Msg::DirectoryError(String::new()),
            Msg::LoginRefused(String::new()),
            Msg::StubList { count: 0, culprit: None },
            Msg::StubList { count: 0, culprit: Some((String::new(), String::new())) },
            Msg::ProxyLost,
            Msg::ConnectFirst,
            Msg::NoAddress { callsign: String::new() },
            Msg::NodeOffline(0),
            Msg::Refreshing,
            Msg::FavoritesNotSaved(String::new()),
        ];
        for m in todas {
            let i = indice().get(m.key()).unwrap_or_else(|| panic!("sem textos: {}", m.key()));
            let mut esperadas: Vec<String> = m.args().iter().map(|(k, _)| k.to_string()).collect();
            esperadas.sort();
            assert_eq!(marcas(TEXTOS[*i].1[0]), esperadas, "{}", m.key());
        }
    }

    /// Every key the window asks for is in the table: the ones written as t("…") or tf("…") in the sources, and
    /// the ones made at run time (continents, days, alarms, the navigation).
    #[test]
    fn every_key_used_exists() {
        let fontes = [
            include_str!("main.rs"),
            include_str!("definicoes.rs"),
            include_str!("agenda.rs"),
            include_str!("continentes.rs"),
            include_str!("mapa.rs"),
            include_str!("chamada_cq.rs"),
            include_str!("teste_rede.rs"),
        ];
        let mut usadas = Vec::new();
        for f in fontes {
            for inicio in ["t(\"", "tf(\""] {
                for (i, _) in f.match_indices(inicio) {
                    let antes = f[..i].chars().last().unwrap_or(' ');
                    if antes.is_alphanumeric() || antes == '_' {
                        continue;
                    }
                    let resto = &f[i + inicio.len()..];
                    usadas.push(resto[..resto.find('"').unwrap()].to_string());
                }
            }
            // tf(\n "key", …) and the keys of the navigation rows
            for (i, _) in f.match_indices("tf(\n") {
                let resto = f[i + 4..].trim_start();
                if let Some(r) = resto.strip_prefix('"') {
                    usadas.push(r[..r.find('"').unwrap()].to_string());
                }
            }
        }
        for c in ["EU", "AF", "AS", "NA", "SA", "OC", "AN"] {
            usadas.push(format!("ct_{c}"));
        }
        for d in 0..7 {
            usadas.push(format!("d_{d}"));
        }
        for k in [
            "al_in", "al_out", "al_free", "al_busy", "al_on", "al_off", "pa_unit", "pa_unit_worked", "nav_dir", "nav_world",
            "nav_mine", "n_all", "n_rep", "n_link", "n_conf", "n_user", "n_new", "n_countries", "n_map", "n_worked", "n_fav",
            "n_alarms", "n_hist", "n_agenda",
        ] {
            usadas.push(k.to_string());
        }
        assert!(usadas.len() > 150, "{}", usadas.len());
        for k in usadas {
            assert!(indice().contains_key(k.as_str()), "falta a chave {k}");
        }
    }

    #[test]
    fn no_brazilian_forms_in_portuguese() {
        let proibidas = ["arquivo", "usuário", "senha", "tela", "registrar", "deletar", "contato", "você", "baixar"];
        for (k, l) in TEXTOS {
            let pt = l[0].to_lowercase();
            for p in proibidas {
                assert!(!pt.split(|c: char| !c.is_alphanumeric()).any(|w| w == p), "{k}: «{p}»");
            }
        }
    }
}
