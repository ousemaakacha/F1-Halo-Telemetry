# Roadmap Race Performance Intelligence

## Gate dopo hotfix v7.1 — 10 dicembre 2026

Fase 1 ancora aperta alla validazione reale della nuova Release; Fase 2 bloccata.
Priorità: preflight Live senza giri, Mixed breve soltanto con Live utilizzabile,
FLBK Canada mirato ed export A/B breve. Riprendere poi soltanto le prove ancora
necessarie del piano precedente. [Piano v7.1](RIE_V7_1_REAL_WORLD_TEST_PLAN.md).

L'eventuale sufficienza di UDP per un futuro esperimento deterministico di
coaching può essere valutata dopo il gate e la decisione dell'utente. Non è
stata implementata: nessun Driving Coach, Adaptive Learning, cloud o AI generativa.

## Priorità corrente — 10 dicembre 2026

La stabilizzazione v7 precede ogni incremento coach. La revisione implementa
identità attive per Mixed, reset dell'acquisizione, confini Swofty asincroni,
prima partenza TT, riacquisizione metadati e diagnostica recorder/capacità.
L'esecuzione locale e le prove storiche non aprono il gate reale:
[stato v7](RIE_V7_VALIDATION_GATE.json), [protocollo](RIE_V7_REAL_WORLD_TEST_PLAN.md).

Ordine vincolante: nuove catture della Release v7 per A/B/C/C2/C3, parità completa
live/replay, pause/Flashback, interruzioni e prova prolungata; poi valutazione
esplicita della Fase 1. Driving Coach, Adaptive Learning, cloud e AI restano
bloccati. Anche dopo la validazione serve autorizzazione esplicita per la Fase 2.
Il seguito storico descrive proposte e dipendenze, non un'autorizzazione attuale.

Aggiornamento 7 dicembre 2026: fondazione v4 con input UDP conservati nel misto,
diagnostica per campioni unici, History tardiva, canali opzionali v2, recorder
segmentato/manifest, replay/raw reprocessing e bundle. Lo stato tecnico e le
evidenze sono in [RIE_FOUNDATION_HARDENING_REPORT](RIE_FOUNDATION_HARDENING_REPORT.md).
H01/H02 del DATASET_GUIDE sono la prossima verifica in gioco; poi un osservatore
di frenata offline/shadow secondo [DRIVING_COACH_V1](DRIVING_COACH_V1.md).
Nessuna promozione live, ML, cloud o generazione AI anticipata.

Stato del 6 dicembre 2026: discovery del primo incremento conclusa; nucleo 1–3
utilizzabile con recorder, replay e matematica verificata su dati sintetici.
Geometria ancora sperimentale; la milestone 8 dispone dei primi report JSON.
Le funzioni estese delle milestone restano aperte. Coach, battaglie, voce,
strategie e AI attendono i rispettivi dati e criteri di validazione.

| Milestone | Incremento | Dipendenze e criterio di uscita |
|---|---|---|
| 0 — Discovery | Inventario, fonti, PRD/SRS e contratto | Documenti collegati e limiti dichiarati |
| 1 — Dati | Recorder, replay, lifecycle, diagnostica | Round trip deterministico e gestione interruzioni |
| 2 — Pista | Traiettoria e segmenti sperimentali | Geometria sintetica nota; poi confronto con guida reale |
| 3 — Riferimenti | Confronto spaziale e microsettori | Delta sintetici noti; nessun confronto su dati mancanti |
| 4 — Coach | Frenata, accelerazione, curve, marce | Dataset annotato e misura dei falsi positivi |
| 5 — Battaglie | Velocità relativa e contesto radar | Dataset multi-auto e condizioni di annullamento |
| 6 — Ingegnere | Priorità, deduplica, TTS e overlay | Eventi affidabili e latenza misurata |
| 7 — Strategia | Risorse, traffico, pit | Carburante, gomme, regole e validazione delle previsioni |
| 8 — Analytics | Grafici, report, profilo | Persistenza stabile e confronti compatibili |
| 9 — Adattamento | Statistiche storiche | Dati separati per sessione e condizioni |
| 10 — Avanzate | Voce, setup e AI opzionale | Fondamenta validate, fallback deterministico |
| 11 — Qualità | Prestazioni e regressioni | Misure sintetiche e in gioco, continuative |

Il primo ciclo consegna un percorso verticale per 1–3 e statistiche di base. Non dichiara complete le milestone estese. Le successive funzioni attendono i dati richiesti in [DATASET_GUIDE.md](DATASET_GUIDE.md).
