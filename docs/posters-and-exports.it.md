# Poster, Schede ed Esportazioni

MyBestReviews è progettato intorno a un flusso su pagina singola da vetrina: ogni poster viene renderizzato alle esatte dimensioni di stampa o schermo, con **zero scorrimento** e misurazione deterministica dei caratteri TrueType affinché nessuna recensione venga mai troncata a metà frase.

---

## 1. Filtri Offline e Rilevamento Lingua

Nel pannello sinistro (**1. Sfoglia e filtra recensioni**), tutti i filtri funzionano **100% offline**:

- **Lingue rilevate automaticamente e bandierine**: Le recensioni vengono etichettate localmente con un motore ibrido lessicale + trigrammi, mostrando una piccola bandierina vettoriale sia nell'elenco a sinistra sia sul foglio del poster. Clicca una pillola lingua (es. `Italiano`, `English`, `Français`) per filtrare una sola lingua, oppure `Tutte / Miste` per vederle tutte insieme. Le recensioni lunghe appaiono compatte a 3 righe nella colonna sinistra e si espandono con un clic, restando sempre integrali sul poster.
- **Riclassificare recensioni brevi**: Se un'esclamazione di una sola parola come *"Top!"* o *"Super!"* viene etichettata come `Breve/Tutte`, puoi correggere il suo tag lingua tramite il piccolo menu a tendina sulla scheda. È l'unico metadato modificabile — il testo originale resta intatto.
- **Punteggio minimo e periodo**: Filtra per `Solo 5.0`, `4.0+`, `3.0+` o `1.0+`, e restringi per `Tutto il periodo`, `Ultimi 30 giorni`, `Ultimi 6 mesi`, `Ultimi 12 mesi` o un intervallo di date personalizzato.
- **Ordine**: Ordina offline per **Più recenti prima** o **Voto più alto prima**, oppure scegli un preset AI opzionale se hai attivato l'Assistente AI.

---

## 2. Schede di Selezione Salvate

Usa la barra delle schede sotto l'intestazione per mantenere più bacheche indipendenti per ciascuna piattaforma — ad esempio:

- *Vetrina Italiano* — A4 Orizzontale, Vetrina con barra laterale, recensioni italiane
- *Main Display (English)* — A4 Verticale, recensioni inglesi a 5 stelle
- *Schermo Banco (16:9)* — Schermo digitale Orizzontale, Hero in evidenza

Ogni scheda memorizza autonomamente **filtri**, **recensioni selezionate con ordine manuale esatto** (trascinamento drag-and-drop direttamente sul foglio di anteprima, dalla colonna sinistra al foglio, fuori dal foglio per rimuovere, oppure tramite `↑` / `↓`) e **impostazioni di layout**. Usa **+ Nuova selezione**, **Duplica**, **Rinomina** ed **Elimina** per gestire le bacheche.

---

## 3. Modelli, Formati e Adatta a 1 Pagina

Nel pannello destro (**Anteprima pagina singola ed esportazione**):

| Controllo | Opzioni |
| :--- | :--- |
| **Modello** | Griglia classica con intestazione · Vetrina con barra laterale · Hero in evidenza + griglia |
| **Formato** | Stampa A4 (`210 × 297 mm`) · Stampa US Letter · Schermo digitale (`16:9` / `9:16`) |
| **Orientamento** | Verticale · Orizzontale |
| **Altezza intestazione voto** | Compatta (S) · Standard (M) · Grande (L) · Banner Hero (XL) |
| **Dimensione testo recensioni** | **Adatta a 1 pagina** (consigliato) oppure cursore manuale `8–20 pt` con avviso di overflow in tempo reale |
| **Opzioni** | Mostra QR nella pagina principale · Mostra bandierine lingua · Includi risposte del proprietario · Mostra "Tradotto da Google" (Google Maps) |

!!! note "Protezione anti-taglio (Overflow)"
    Con **Adatta a 1 pagina** attivo, il motore di layout calcola gli a-capo esatti usando le metriche del font TrueType Inter integrato e sceglie automaticamente la dimensione carattere più leggibile e il numero di colonne adatti a stare in una singola pagina senza tagli. Se passi alla regolazione manuale e superi l'altezza del foglio, un avviso giallo ti segnala i punti in eccesso prima dell'esportazione.

---

## 4. QR sul Poster Principale vs. Scheda QR da Banco Separata

- Disattiva **Mostra QR nella pagina principale** per recuperare ulteriore spazio per le recensioni sul poster principale.
- Seleziona **Scheda QR separata** nel selettore di anteprima per visualizzare la **scheda QR A6 da banco / cavalierino**, generata sempre dal link recensioni del tuo locale.

---

## 5. Lingua Interfaccia vs. Lingua Etichette Poster

- **Lingua interfaccia (`EN` | `IT` nella barra superiore)**: Traduce esclusivamente l'interfaccia dell'app desktop (menu, filtri, pulsanti, finestre).
- **Lingua etichette poster (dentro *Negozio e QR*)**: Controlla i testi stampati sul poster esportato e sulla scheda QR — come *"Basato su N recensioni"*, *"Lascia una recensione"*, *"Risposta del proprietario"* e le date permanenti — in **English, Italiano, Français, Deutsch, Español, Português o Nederlands**.

---

## 6. Esportazione PDF e SVG Vettoriali

Clicca **Esporta PDF pagina**, **Esporta SVG pagina**, **Esporta PDF scheda QR** oppure **QR SVG**. Ogni esportazione:

1. Avvia un download immediato nell'app.
2. Salva automaticamente una copia con data e ora in `~/MyBestReviews/exports/` (con pulsante rapido **Apri cartella esportazioni** nel banner di conferma).
3. Incorpora forme vettoriali nitide e font Inter così la stampa rimane perfetta a qualsiasi risoluzione DPI.
