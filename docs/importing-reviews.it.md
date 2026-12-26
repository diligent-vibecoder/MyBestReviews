# Importare Recensioni Reali

MyBestReviews si apre in **modalità demo** per consentirti di sperimentare subito modelli, schede per lingua e dimensioni del testo prima di collegare la tua attività. Appena importi le recensioni reali per una piattaforma (**Google Maps** o **Tripadvisor**), l'app passa quell'area di lavoro in **modalità live** e rimuove definitivamente la filigrana demo.

!!! tip "Aree di lavoro separate"
    Google Maps e Tripadvisor mantengono profili negozio, archivi recensioni e schede di selezione completamente separati. Puoi usarne uno solo o entrambi in autonomia.

---

## Recensioni Google Maps

Clicca il pulsante **`?`** nella barra superiore mentre sei su **Google Maps** per aprire la procedura di importazione.

=== "Opzione A: Google Takeout (Consigliata)"

    Funziona subito in 2 minuti per qualsiasi proprietario verificato di un Profilo dell'attività Google — senza attendere l'approvazione delle API Google Cloud — ed esporta il **100% delle recensioni storiche**.

    1. Accedi a [takeout.google.com](https://takeout.google.com/) con l'account Google proprietario dell'attività.
    2. Clicca **Deseleziona tutto**, scorri verso il basso e seleziona solo **Profilo dell'attività Google** (*Google Business Profile*).
    3. Clicca **Passaggio successivo → Crea esportazione** e scarica l'archivio `.zip` quando è pronto.
    4. In MyBestReviews inserisci opzionalmente un **Nome negozio** personalizzato e il tuo **link QR "Scrivi una recensione"** (dal Profilo dell'attività Google → *Richiedi recensioni*).
    5. Seleziona il file `.zip` scaricato (o `reviews.json` estratto) e clicca **Importa Google Takeout ufficiale ed esci dalla demo**.

=== "Opzione B: API OAuth 2.0 Google Business Profile"

    Ideale se disponi già dell'approvazione della quota Google Business Profile API e desideri sincronizzare in un clic tramite `accounts.locations.reviews.list`.

    1. Il Profilo dell'attività Google deve essere verificato da **oltre 60 giorni** e indicare un sito web.
    2. Crea un progetto nella [Google Cloud Console](https://console.cloud.google.com/) (i nuovi progetti partono con quota `0 QPM`) e invia il modulo *Business Profile API Access Request* di Google.
    3. Dopo l'approvazione, abilita *My Business Account Management API* e *Business Information API*, quindi crea un **ID client OAuth 2.0 per desktop**.
    4. Incolla **Client ID** e **Client Secret** in MyBestReviews e clicca **Accedi con Google e sincronizza tutto**.

---

## Recensioni Tripadvisor

Passa a **Tripadvisor** nella barra superiore e clicca **`?`** per aprire la finestra di configurazione Tripadvisor.

=== "Opzione A: Tripadvisor Content API (Piano Gratuito)"

    La Content API ufficiale di Tripadvisor rilascia subito chiavi sviluppatore gratuite (5.000 chiamate/mese) e scarica voto a bolle in tempo reale, numero totale di recensioni e fino a **5 recensioni ufficiali per lingua** (es. 5 inglese + 5 italiano + 5 francese + 5 tedesco + 5 spagnolo).

    1. Crea una chiave sviluppatore gratuita su [tripadvisor.com/developers](https://www.tripadvisor.com/developers).
    2. Incolla la chiave API e l'URL Tripadvisor del tuo locale (contenente `-d1234567-`) oppure l'ID numerico.
    3. Clicca **Scarica recensioni ufficiali Tripadvisor ed esci dalla demo**.

=== "Opzione B: Archivio JSON o CSV in Sola Lettura"

    Poiché la Content API ufficiale di Tripadvisor si limita a 5 recensioni per lingua, puoi importare un archivio storico JSON o CSV più ampio esportato dal Centro Gestione o da un tuo archivio.

    1. Inserisci il **Nome negozio sul poster** e il **link QR "Scrivi una recensione"**.
    2. Seleziona il file `.json` o `.csv` e clicca **Importa archivio ed esci dalla demo**.

---

## Integrità Integrale e Traduzioni Google

- **Archiviazione in sola lettura**: Ogni recensione importata viene salvata integralmente in SQLite (`mybestreviews.db`). Testo, voto, nome autore e data non possono essere modificati.
- **Separazione automatica delle traduzioni**: Le esportazioni Google spesso concatenano `(Translated by Google)` insieme a `(Original)`. MyBestReviews rileva e separa automaticamente questi blocchi affinché le recensioni vengano mostrate nella **lingua originale del cliente** per impostazione predefinita.
- **Opzione traduzione con attribuzione**: Nell'area Google Maps puoi attivare **Mostra "Tradotto da Google" se disponibile** nella barra di layout per visualizzare la traduzione Google con chiara attribuzione.
- **Tornare in modalità demo**: Puoi passare in qualsiasi momento tra Modalità demo e Recensioni reali verificate aprendo **Negozio e QR**.
