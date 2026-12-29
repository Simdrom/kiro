//! The setup's texts, in Kiro's languages. English is the key; the Windows display language
//! picks the column.

use std::sync::OnceLock;

const CODES: [&str; 7] = ["en", "es", "fr", "de", "it", "nb", "ko"];

#[rustfmt::skip]
const TEXT: &[[&str; 7]] = &[
    ["Kiro Setup", "Instalación de Kiro", "Installation de Kiro", "Kiro-Setup", "Installazione di Kiro", "Kiro-installasjon", "Kiro 설치"],
    ["Version {0}", "Versión {0}", "Version {0}", "Version {0}", "Versione {0}", "Versjon {0}", "버전 {0}"],
    ["Kiro is not installed on this computer.", "Kiro no está instalado en este equipo.", "Kiro n'est pas installé sur cet ordinateur.", "Kiro ist auf diesem Computer nicht installiert.", "Kiro non è installato su questo computer.", "Kiro er ikke installert på denne datamaskinen.", "이 컴퓨터에 Kiro가 설치되어 있지 않습니다."],
    ["Kiro {0} is installed in {1}", "Kiro {0} está instalado en {1}", "Kiro {0} est installé dans {1}", "Kiro {0} ist installiert in {1}", "Kiro {0} è installato in {1}", "Kiro {0} er installert i {1}", "Kiro {0}이(가) {1}에 설치되어 있습니다"],
    ["Kiro is open: it will be closed first.", "Kiro está abierto: se cerrará antes.", "Kiro est ouvert : il sera d'abord fermé.", "Kiro ist geöffnet und wird zuerst geschlossen.", "Kiro è aperto: verrà chiuso prima.", "Kiro er åpent og lukkes først.", "Kiro가 실행 중입니다. 먼저 종료합니다."],
    ["Installs Kiro for your user only, without administrator rights.", "Instala Kiro solo para tu usuario, sin permisos de administrador.", "Installe Kiro pour votre utilisateur uniquement, sans droits d'administrateur.", "Installiert Kiro nur für Ihren Benutzer, ohne Administratorrechte.", "Installa Kiro solo per il tuo utente, senza diritti di amministratore.", "Installerer Kiro bare for brukeren din, uten administratorrettigheter.", "관리자 권한 없이 현재 사용자에게만 Kiro를 설치합니다."],
    ["Kiro {0} will be updated to {1}. Your games, sessions and settings are kept.", "Kiro {0} se actualizará a {1}. Tus juegos, sesiones y ajustes se conservan.", "Kiro {0} sera mis à jour vers {1}. Vos jeux, sessions et réglages sont conservés.", "Kiro {0} wird auf {1} aktualisiert. Spiele, Sitzungen und Einstellungen bleiben erhalten.", "Kiro {0} verrà aggiornato a {1}. Giochi, sessioni e impostazioni vengono mantenuti.", "Kiro {0} oppdateres til {1}. Spill, økter og innstillinger beholdes.", "Kiro {0}을(를) {1}(으)로 업데이트합니다. 게임, 세션, 설정은 유지됩니다."],
    ["This version is already installed. Installing it again repairs it.", "Esta versión ya está instalada. Instalarla de nuevo la repara.", "Cette version est déjà installée. La réinstaller la répare.", "Diese Version ist bereits installiert. Eine Neuinstallation repariert sie.", "Questa versione è già installata. Reinstallarla la ripara.", "Denne versjonen er allerede installert. Å installere den på nytt reparerer den.", "이 버전이 이미 설치되어 있습니다. 다시 설치하면 복구됩니다."],
    ["Kiro {0} is newer than this setup. You can go back to {1}; your data is kept.", "Kiro {0} es más nuevo que este instalador. Puedes volver a {1}; tus datos se conservan.", "Kiro {0} est plus récent que ce programme d'installation. Vous pouvez revenir à {1} ; vos données sont conservées.", "Kiro {0} ist neuer als dieses Setup. Sie können zu {1} zurückkehren; Ihre Daten bleiben erhalten.", "Kiro {0} è più recente di questa installazione. Puoi tornare a {1}; i tuoi dati vengono mantenuti.", "Kiro {0} er nyere enn denne installasjonen. Du kan gå tilbake til {1}; dataene dine beholdes.", "Kiro {0}이(가) 이 설치 프로그램보다 최신입니다. {1}(으)로 되돌릴 수 있으며 데이터는 유지됩니다."],
    ["Kiro {0} has changed your data in a way that Kiro {1} cannot read, so going back is not possible. Nothing has been changed.", "Kiro {0} ha cambiado tus datos de una forma que Kiro {1} no puede leer, así que no se puede volver atrás. No se ha cambiado nada.", "Kiro {0} a modifié vos données d'une façon que Kiro {1} ne peut pas lire : impossible de revenir en arrière. Rien n'a été modifié.", "Kiro {0} hat Ihre Daten so geändert, dass Kiro {1} sie nicht lesen kann. Ein Zurückgehen ist nicht möglich. Es wurde nichts geändert.", "Kiro {0} ha modificato i tuoi dati in un modo che Kiro {1} non può leggere, quindi non è possibile tornare indietro. Non è stato cambiato nulla.", "Kiro {0} har endret dataene dine på en måte Kiro {1} ikke kan lese, så det er ikke mulig å gå tilbake. Ingenting er endret.", "Kiro {0}이(가) 데이터를 Kiro {1}에서 읽을 수 없는 형식으로 변경했으므로 되돌릴 수 없습니다. 아무것도 변경되지 않았습니다."],
    ["Desktop shortcut", "Acceso directo en el escritorio", "Raccourci sur le bureau", "Desktop-Verknüpfung", "Collegamento sul desktop", "Snarvei på skrivebordet", "바탕 화면 바로 가기"],
    ["Open Kiro when done", "Abrir Kiro al terminar", "Ouvrir Kiro à la fin", "Kiro danach öffnen", "Apri Kiro al termine", "Åpne Kiro når det er ferdig", "완료 후 Kiro 열기"],
    ["Install", "Instalar", "Installer", "Installieren", "Installa", "Installer", "설치"],
    ["Update to {0}", "Actualizar a {0}", "Mettre à jour vers {0}", "Auf {0} aktualisieren", "Aggiorna a {0}", "Oppdater til {0}", "{0}(으)로 업데이트"],
    ["Reinstall", "Reinstalar", "Réinstaller", "Neu installieren", "Reinstalla", "Installer på nytt", "다시 설치"],
    ["Go back to {0}", "Volver a {0}", "Revenir à {0}", "Zurück zu {0}", "Torna a {0}", "Gå tilbake til {0}", "{0}(으)로 되돌리기"],
    ["Uninstall…", "Desinstalar…", "Désinstaller…", "Deinstallieren…", "Disinstalla…", "Avinstaller…", "제거…"],
    ["Uninstall", "Desinstalar", "Désinstaller", "Deinstallieren", "Disinstalla", "Avinstaller", "제거"],
    ["Back", "Atrás", "Retour", "Zurück", "Indietro", "Tilbake", "뒤로"],
    ["Close", "Cerrar", "Fermer", "Schließen", "Chiudi", "Lukk", "닫기"],
    ["Removes Kiro and its shortcuts from this computer.", "Elimina Kiro y sus accesos directos de este equipo.", "Supprime Kiro et ses raccourcis de cet ordinateur.", "Entfernt Kiro und seine Verknüpfungen von diesem Computer.", "Rimuove Kiro e i suoi collegamenti da questo computer.", "Fjerner Kiro og snarveiene fra denne datamaskinen.", "이 컴퓨터에서 Kiro와 바로 가기를 제거합니다."],
    ["Also delete games, sessions and settings", "Borrar también juegos, sesiones y ajustes", "Supprimer aussi les jeux, sessions et réglages", "Auch Spiele, Sitzungen und Einstellungen löschen", "Elimina anche giochi, sessioni e impostazioni", "Slett også spill, økter og innstillinger", "게임, 세션, 설정도 함께 삭제"],
    ["Please wait…", "Espera un momento…", "Veuillez patienter…", "Bitte warten…", "Attendere…", "Vennligst vent…", "잠시 기다려 주세요…"],
    ["Kiro {0} is installed.", "Kiro {0} está instalado.", "Kiro {0} est installé.", "Kiro {0} ist installiert.", "Kiro {0} è installato.", "Kiro {0} er installert.", "Kiro {0}이(가) 설치되었습니다."],
    ["Kiro is uninstalled.", "Kiro se ha desinstalado.", "Kiro est désinstallé.", "Kiro wurde deinstalliert.", "Kiro è stato disinstallato.", "Kiro er avinstallert.", "Kiro가 제거되었습니다."],
    ["Something went wrong", "Algo ha fallado", "Un problème est survenu", "Etwas ist schiefgelaufen", "Qualcosa è andato storto", "Noe gikk galt", "문제가 발생했습니다"],
    ["What's new", "Novedades", "Nouveautés", "Neuigkeiten", "Novità", "Nytt", "새로운 기능"],
    ["Details", "Detalles", "Détails", "Details", "Dettagli", "Detaljer", "자세히"],
    ["Kiro is still open from {0}. Close it and try again.", "Kiro sigue abierto desde {0}. Ciérralo y vuelve a intentarlo.", "Kiro est toujours ouvert depuis {0}. Fermez-le et réessayez.", "Kiro ist noch geöffnet (aus {0}). Schließen Sie es und versuchen Sie es erneut.", "Kiro è ancora aperto da {0}. Chiudilo e riprova.", "Kiro er fortsatt åpent fra {0}. Lukk det og prøv igjen.", "Kiro가 아직 {0}에서 실행 중입니다. 종료한 후 다시 시도하세요."],
    ["This setup was built without Kiro inside.", "Este instalador se creó sin Kiro dentro.", "Ce programme d'installation ne contient pas Kiro.", "Dieses Setup wurde ohne Kiro erstellt.", "Questa installazione è stata creata senza Kiro.", "Denne installasjonen ble laget uten Kiro.", "이 설치 프로그램에는 Kiro가 들어 있지 않습니다."],
    ["Could not write {0}: {1}", "No se pudo escribir {0}: {1}", "Impossible d'écrire {0} : {1}", "{0} konnte nicht geschrieben werden: {1}", "Impossibile scrivere {0}: {1}", "Kunne ikke skrive {0}: {1}", "{0}을(를) 쓸 수 없습니다: {1}"],
    ["Could not remove {0}: {1}", "No se pudo borrar {0}: {1}", "Impossible de supprimer {0} : {1}", "{0} konnte nicht entfernt werden: {1}", "Impossibile rimuovere {0}: {1}", "Kunne ikke fjerne {0}: {1}", "{0}을(를) 제거할 수 없습니다: {1}"],
    ["Closing Kiro…", "Cerrando Kiro…", "Fermeture de Kiro…", "Kiro wird geschlossen…", "Chiusura di Kiro…", "Lukker Kiro…", "Kiro를 종료하는 중…"],
    ["Installing files…", "Instalando archivos…", "Installation des fichiers…", "Dateien werden installiert…", "Installazione dei file…", "Installerer filer…", "파일을 설치하는 중…"],
    ["Creating shortcuts…", "Creando accesos directos…", "Création des raccourcis…", "Verknüpfungen werden erstellt…", "Creazione dei collegamenti…", "Lager snarveier…", "바로 가기를 만드는 중…"],
    ["Finishing up…", "Terminando…", "Finalisation…", "Wird abgeschlossen…", "Completamento…", "Fullfører…", "마무리하는 중…"],
    ["Opening Kiro…", "Abriendo Kiro…", "Ouverture de Kiro…", "Kiro wird geöffnet…", "Apertura di Kiro…", "Åpner Kiro…", "Kiro를 여는 중…"],
    ["Updating Kiro to {0}", "Actualizando Kiro a {0}", "Mise à jour de Kiro vers {0}", "Kiro wird auf {0} aktualisiert", "Aggiornamento di Kiro a {0}", "Oppdaterer Kiro til {0}", "Kiro {0}(으)로 업데이트하는 중"],
];

/// The column of the Windows display language, English when Kiro does not speak it.
pub fn column() -> usize {
    static COLUMN: OnceLock<usize> = OnceLock::new();
    *COLUMN.get_or_init(|| {
        let locale = sys_locale::get_locale().unwrap_or_default().to_lowercase();
        let lang = locale.split(['-', '_']).next().unwrap_or("");
        let lang = if matches!(lang, "no" | "nn") { "nb" } else { lang };
        CODES.iter().position(|c| *c == lang).unwrap_or(0)
    })
}

pub fn t(key: &str) -> String {
    tf(key, &[])
}

/// The text for `key`, with {0}, {1}… replaced by `args`.
pub fn tf(key: &str, args: &[&str]) -> String {
    let row = TEXT.iter().find(|r| r[0] == key);
    debug_assert!(row.is_some(), "no text for {key}");
    let mut s = row.map_or(key, |r| r[column()]).to_owned();
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("{{{i}}}"), a);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_text_and_placeholder() {
        for row in TEXT {
            for cell in row {
                assert!(!cell.is_empty(), "{}", row[0]);
                for i in 0..3 {
                    let p = format!("{{{i}}}");
                    assert_eq!(cell.contains(&p), row[0].contains(&p), "{cell}");
                }
            }
        }
    }
}
