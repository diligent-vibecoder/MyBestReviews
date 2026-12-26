# MyBestReviews

[English](README.md) · **Italiano**

[![Scarica App Desktop](https://img.shields.io/github/v/release/diligent-vibecoder/MyBestReviews?include_prereleases&label=Scarica%20App%20Desktop&style=for-the-badge&logo=github&color=2ea44f)](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest)
[![Guida all'uso](https://img.shields.io/badge/Docs-Guida%20all%27uso-2563eb?style=for-the-badge&logo=readthedocs&logoColor=white)](docs/USAGE.md)

[![CI](https://github.com/diligent-vibecoder/MyBestReviews/actions/workflows/ci.yml/badge.svg)](https://github.com/diligent-vibecoder/MyBestReviews/actions/workflows/ci.yml)
[![Build & Publish Release](https://github.com/diligent-vibecoder/MyBestReviews/actions/workflows/release.yml/badge.svg)](https://github.com/diligent-vibecoder/MyBestReviews/actions/workflows/release.yml)
[![Licenza: CC0-1.0](https://img.shields.io/badge/Licenza-CC0_1.0-lightgrey.svg)](LICENSE)
[![Piattaforme](https://img.shields.io/badge/piattaforme-Windows%20%7C%20macOS%20%7C%20Linux-blue.svg)](#scarica-lapp-desktop)

Una leggera app desktop basata su **Tauri v2 + Rust + SQLite** che permette a piccoli negozi, bar e ristoranti di mostrare recensioni autentiche di **Google Maps** e **Tripadvisor** insieme al punteggio complessivo su un unico poster stampabile o su schermo digitale (**PDF e SVG** vettoriali), **senza scorrimento** e **senza possibilità di modificare le recensioni**.

---

## Scarica l'App Desktop

Scarica il programma di installazione precompilato per il tuo sistema operativo qui sotto, oppure sfoglia [**Tutte le Release →**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest).

| Sistema Operativo | Installer Principale (Download 1-Click) | Formati Alternativi |
| :--- | :--- | :--- |
| **Windows** (x64) | [**⬇ Scarica Setup `.exe`**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Windows_x64-setup.exe) | [Installer `.msi`](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Windows_x64.msi) |
| **macOS** (Apple Silicon M1–M4) | [**⬇ Scarica `.dmg` (Apple Silicon)**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_macOS_AppleSilicon.dmg) | — |
| **macOS** (Intel x64) | [**⬇ Scarica `.dmg` (Intel x64)**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_macOS_Intel.dmg) | — |
| **Linux** (x86_64) | [**⬇ Scarica `.deb` (Ubuntu / Debian)**](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Linux_amd64.deb) | [`.AppImage` (Universale)](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Linux_amd64.AppImage) · [`.rpm` (Fedora / RHEL)](https://github.com/diligent-vibecoder/MyBestReviews/releases/latest/download/MyBestReviews_Linux_x86_64.rpm) |

> [!NOTE]
> **Installer non firmati:** I pacchetti precompilati non sono attualmente firmati digitalmente. Su **macOS**, esegui `xattr -cr /Applications/MyBestReviews.app` se Gatekeeper blocca il primo avvio; su **Windows**, clicca **Ulteriori informazioni → Esegui comunque** in SmartScreen. Consulta [**docs/USAGE.md**](docs/USAGE.md#installing-unsigned-builds) (in inglese) per le istruzioni complete.

---

## Funzionalità Principali

- **Aree di lavoro separate per Google Maps e Tripadvisor**: Temi chiari autentici in linea con Google Maps (blu + stelle dorate) e Tripadvisor (verde smeraldo + bolle di valutazione).
- **Recensioni 100% integrali e non modificabili**: Commenti dei clienti, punteggi e date non possono essere alterati. I blocchi aggiuntivi `(Translated by Google)` vengono separati automaticamente così le recensioni restano nella loro lingua originale per impostazione predefinita (con un'opzione attivabile per mostrare la traduzione con attribuzione).
- **Interfaccia bilingue (Italiano / Inglese)**: Selettore rapido **EN / IT** nell'intestazione (con rilevamento automatico della lingua del sistema al primo avvio), indipendente dalla lingua scelta per le etichette del poster stampabile.
- **Filtri offline + classifica AI opzionale**: Rilevamento lingua locale istantaneo e filtri per voto e periodo — più classifica di qualità opzionale tramite OpenRouter (`typesafe/jev-1.14`) con risultati salvati in cache (**Scritte meglio in assoluto**, **Brevi ed efficaci**, **Racconti dettagliati**).
- **Schede di selezione multiple salvate**: Mantieni bacheche separate per piattaforma o lingua (es. *Main Window (English)*, *Vetrina Italiano*, *Schermo 16:9*), con **Adatta a 1 pagina** automatico o regolazione manuale del carattere con protezione anti-taglio.
- **Poster principale + scheda QR da banco**: Attiva o disattiva il codice QR *"Lascia una recensione"* sul foglio principale mentre l'app genera sempre una scheda QR stampabile separata (PDF e SVG vettoriali).
- **Modalità demo + guida integrata (`?`)**: Include recensioni demo multilingua con filigrana e istruzioni passo-passo per caricare le tue recensioni reali.

## Documentazione

- [**Guida all'uso e configurazione (`docs/USAGE.md`)**](docs/USAGE.md) *(in inglese)* — Installazione build non firmate, importazione recensioni da Google Maps / Tripadvisor, configurazione AI OpenRouter opzionale ed esportazione poster.
- [**Compilazione e rilascio (`docs/BUILDING.md`)**](docs/BUILDING.md) *(in inglese)* — Prerequisiti di sviluppo locale, esecuzione dei test, creazione installer, pubblicazione GitHub Releases e codici di attivazione cifrati opzionali.

## Avvio Rapido (Sviluppo)

```bash
# Esegui unit test e integration test in Rust
cargo test --manifest-path src-tauri/Cargo.toml

# Avvia l'app desktop Tauri v2
cargo run --manifest-path src-tauri/Cargo.toml

# Oppure avvia un server di anteprima HTTP locale su http://127.0.0.1:8788
cargo run --manifest-path src-tauri/Cargo.toml -- serve --port 8788
```

## Licenza

Rilasciato nel pubblico dominio con licenza [**CC0 1.0 Universal**](LICENSE).
