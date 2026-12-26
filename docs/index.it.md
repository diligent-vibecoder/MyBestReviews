# MyBestReviews

**MyBestReviews** è una leggera app desktop basata su **Tauri v2 + Rust + SQLite** pensata per aiutare piccoli negozi, bar, panifici e ristoranti a trasformare le recensioni autentiche di **Google Maps** e **Tripadvisor** in poster stampabili su pagina singola o schermi digitali — esportati in **PDF e SVG vettoriali**, con **zero scorrimento** e **zero modifiche alle recensioni**.

```mermaid
flowchart LR
    A["Importa Recensioni Reali\n(Google Takeout / OAuth / Tripadvisor)"] --> B["Archivio SQLite Locale\n(100% Integrali e Sola Lettura)"]
    B --> C["Filtri Offline & Jev AI Opzionale\n(Lingua, Voto, Periodo)"]
    C --> D["Schede di Selezione Salvate\n(es. Vetrina IT, Window EN, 16:9)"]
    D --> E["Poster Vettoriale 1 Pagina\n& Scheda QR da Banco (PDF / SVG)"]
```

---

## Punti di Forza

- **Aree di lavoro dedicate per Google Maps e Tripadvisor**: Passa facilmente tra Google Maps (accento blu + stelle dorate) e Tripadvisor (verde smeraldo + bolle di valutazione) in modalità chiara ad alto contrasto.
- **Recensioni 100% integrali e non modificabili**: Commenti dei clienti, voti, nomi degli autori e date sono archiviati in sola lettura in un database SQLite locale. I blocchi aggiuntivi `(Translated by Google)` vengono separati automaticamente affinché le recensioni restino nella lingua originale per impostazione predefinita, con un'opzione attivabile per mostrare la traduzione con attribuzione.
- **Interfaccia bilingue (`EN` / `IT`) + 7 lingue per le etichette del poster**: Cambia la lingua dell'app tra **English** e **Italiano** con un clic dalla barra superiore, in modo indipendente dalla lingua delle etichette stampate sul poster (`en`, `it`, `fr`, `de`, `es`, `pt`, `nl`).
- **Filtri offline + classifica AI opzionale**: Rilevamento lingua locale istantaneo, punteggio minimo e filtri per periodo funzionano completamente offline senza alcuna chiave API. Opzionalmente puoi collegare OpenRouter (`typesafe/jev-1.14`) per ordinare le recensioni per chiarezza, specificità e calore del testo — per singola lingua.
- **Schede di selezione multiple salvate**: Gestisci bacheche separate per vetrina, lingua o orientamento schermo, con **Adatta a 1 pagina** automatico e protezione anti-taglio.
- **Poster principale + scheda QR da banco separata**: Attiva o disattiva il codice QR *"Lascia una recensione"* sul foglio principale mentre l'app genera sempre una scheda QR A6 stampabile separatamente.

---

## Da Dove Iniziare

- **[Installazione e Primo Avvio](installation.md)** — Installer 1-clic per Windows (`.exe`/`.msi`), macOS Apple Silicon e Intel (`.dmg` + istruzioni Gatekeeper) e Linux (`.deb`, `.AppImage`, `.rpm`), più compilazione da sorgente.
- **[Importare Recensioni Reali](importing-reviews.md)** — Esci dalla modalità demo e rimuovi la filigrana con Google Takeout, API OAuth 2.0 Google Business Profile, Tripadvisor Content API o un archivio JSON/CSV in sola lettura.
- **[Poster, Schede ed Esportazioni](posters-and-exports.md)** — Organizza schede di selezione salvate, scegli modelli e formati pagina (A4, US Letter, 16:9/9:16), regola l'auto-adattamento ed esporta fogli PDF e SVG vettoriali.
- **[Classifica AI Opzionale e Rilasci](ai-ranking-and-building.md)** — Configura la classifica AI opzionale OpenRouter (`typesafe/jev-1.14`), testa le query decisionali, crea codici di attivazione cifrati per amici/famiglia e pubblica release automatiche su GitHub.

---

## Domande Frequenti

### MyBestReviews è gratuito?

Sì. MyBestReviews è rilasciato nel pubblico dominio con licenza **CC0 1.0 Universal**. Tutte le funzionalità principali — importazione recensioni, rilevamento lingua offline, filtri, schede salvate, impaginazione su pagina singola ed esportazione PDF/SVG vettoriale — funzionano **100% offline e gratis**, senza alcun account o chiave API.

### Perché l'app si apre in modalità demo con una filigrana?

Lo scraping pubblico di Google Maps e Tripadvisor è limitato e i normali widget pubblici restituiscono solo 5 recensioni di esempio. MyBestReviews si avvia in **modalità demo** con recensioni realistiche multilingua e una filigrana diagonale così puoi provare subito i layout. Appena importi le recensioni reali del tuo negozio, la filigrana scompare definitivamente.

### Posso modificare il testo della recensione di un cliente?

No — per scelta progettuale. MyBestReviews nasce per la **fiducia autentica in vetrina**: commenti, voti, autori e date importati restano rigorosamente in sola lettura. L'unico metadato modificabile è il tag della lingua rilevata (ad esempio per riclassificare una recensione di una sola parola come *"Super!"*).

### Cambiare la lingua dell'interfaccia (`EN` / `IT`) modifica anche il poster?

No. Il selettore **`EN` | `IT`** nella barra superiore cambia esclusivamente l'interfaccia dell'applicazione. Le etichette stampate sul poster (*"Basato su N recensioni"*, date e invito QR) sono gestite separatamente dalla **Lingua etichette poster** dentro **Negozio e QR** (supporta English, Italiano, Français, Deutsch, Español, Português e Nederlands).
