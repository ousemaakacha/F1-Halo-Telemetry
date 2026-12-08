# Roadmap Race Performance Intelligence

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
