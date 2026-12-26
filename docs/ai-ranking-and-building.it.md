# Classifica AI Opzionale e Rilasci

## Classifica di Qualità AI Opzionale (Jev)

Le piccole attività possono scegliere le recensioni completamente a mano senza alcuna chiave API. Quando hai centinaia di recensioni e vuoi individuare velocemente quelle scritte meglio, puoi attivare opzionalmente **Assistente AI** tramite [OpenRouter](https://openrouter.ai/) (`typesafe/jev-1.14`).

### Come Funziona

- **Valutazione per lingua**: Clicca **Assistente AI (Opzionale)** nella barra superiore e inserisci una chiave API OpenRouter personale oppure un codice di attivazione famiglia.
- **Salvataggio in cache SQLite**: Ogni recensione viene valutata una sola volta e salvata localmente in `review_jev_scores` su tre criteri:
  - **Chiarezza** — quanto la recensione risulta scorrevole, naturale e leggibile a colpo d'occhio su un poster da vetrina
  - **Specificità** — dettagli concreti su prodotti, piatti, qualità artigianale o servizio
  - **Calore** — entusiasmo autentico del cliente che invoglia i passanti a entrare
- **Preset di ordinamento**:
  - **Scritte meglio in assoluto** — equilibrio tra chiarezza, specificità e calore
  - **Brevi ed efficaci** — privilegia citazioni concise e incisive per schede compatte
  - **Racconti dettagliati** — mette in evidenza esperienze ricche e articolate
- **Boost specialità opzionale**: Inserisci una frase (es. `pasta fatta a mano` o `gelato al pistacchio`) per premiare le recensioni che citano positivamente la tua specialità.
- **Tester query senza stato**: Apri **Testa query AI** per incollare un testo libero (o scegliere una recensione esistente), controllare il rilevamento lingua offline e ispezionare le distribuzioni di probabilità e il JSON grezzo di richiesta/risposta senza alterare il database.

!!! tip "Imposta un tetto di spesa su OpenRouter"
    Anche se i punteggi Jev vengono salvati in cache locale così ogni recensione è valutata una volta sola, è buona norma creare una chiave OpenRouter con un piccolo limite di spesa (es. 2–5 $).

---

## Build Private con Codici di Attivazione Cifrati

Le release pubbliche includono un `src-tauri/activation_bundle.json` vuoto affinché chiunque possa inserire la propria chiave OpenRouter. Se vuoi compilare un installer privato per familiari o amici condividendo una sola chiave OpenRouter protetta da codici amichevoli (cifrati con **PBKDF2-HMAC-SHA256 + AES-256-GCM**):

```bash
cargo run --manifest-path src-tauri/Cargo.toml -- admin create-codes \
  --openrouter-key "sk-or-v1-LA-TUA-CHIAVE" \
  --code "Panificio Nonna=NONNA-2026" \
  --code "Gelateria Zio=MARCO-2026" \
  --out src-tauri/activation_bundle.json
```

Quindi esegui `npm run build` in locale.

!!! warning "Non committare bundle privati in repository pubblici"
    Non effettuare commit di un `src-tauri/activation_bundle.json` popolato in un repository pubblico se desideri mantenere la chiave condivisa riservata ai tuoi codici.

---

## CI Automatica, Documentazione e Release GitHub

Il repository include tre workflow GitHub Actions:

- **`.github/workflows/ci.yml`** — esegue `cargo test` su Ubuntu a ogni push e pull request su `main`.
- **`.github/workflows/docs.yml`** — compila questo sito bilingue MkDocs Material (`mkdocs build --strict`) e lo pubblica su GitHub Pages a ogni modifica di `docs/**` o `mkdocs.yml` su `main`.
- **`.github/workflows/release.yml`** — compila gli installer nativi per **Windows** (`.exe`, `.msi`), **macOS** (`.dmg` Apple Silicon e Intel) e **Linux** (`.deb`, `.AppImage`, `.rpm`), normalizza i nomi file in formato evergreen e li pubblica su GitHub Releases.

### Pubblicare una Nuova Versione

1. Aggiorna la versione nei file di progetto:
   - `package.json`
   - `src-tauri/Cargo.toml` (e `src-tauri/Cargo.lock`)
   - `src-tauri/tauri.conf.json`
2. Esegui il commit dell'aggiornamento versione su `main`.
3. Crea e invia il tag `v*` corrispondente:
   ```bash
   git tag v0.3.0
   git push origin main --tags
   ```
4. Al termine di **Build & Publish Release**, la nuova release GitHub e tutti i link di download 1-clic si aggiornano automaticamente.
