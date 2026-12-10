# RIE v7.1 — validazione reale minima

Data: 10 dicembre 2026, Europe/Rome. Algoritmo atteso: `rie-deterministic-7.1`.
Le prove locali non completano la Fase 1. Driving Coach e Adaptive Learning
restano bloccati. Le prove v7 già riuscite rimangono evidenza storica: non serve
ripetere subito tutta la batteria.

## 0. Avvio e connettività, senza giri completi

1. Esci normalmente dalla precedente istanza di F1 Halo Telemetry. Avvia
   [Avvia-RIE-v7.1.cmd](../Avvia-RIE-v7.1.cmd). Il launcher verifica il nuovo EXE;
   se manca, ha un hash diverso o trova un'istanza attiva, interrompe l'avvio.
2. Nel titolo del pannello e in Diagnostics verifica **RIE v7.1**, app **0.2.0**
   e Build ID. Il report hotfix e il gate contengono l'identità della Release.
3. Avvia F1 25 tramite Swofty nel contesto offline consentito. Attiva il
   Telemetry Bridge usando l'interfaccia pubblica del provider. Conserva UDP,
   porte, gateway e preferenze già utilizzati; non modificare porte per questa prova.
4. Entra in una sessione e osserva Diagnostics: UDP Ready, Official Ready,
   Live Ready, frame Live in aumento e frequenza osservata. L'apertura di un
   mapping o lo stato Official Ready non dimostrano che Live abbia dati validi.
5. Leggi separatamente HUD, analysis e fusion successes/attempts. Mixed è
   verificabile soltanto con successi di fusione e contributi analitici effettivi.

Se Live rimane Invalid/Incompatible/Initializing, **non iniziare una sessione
lunga**. Conserva diagnostica JSON e una cattura breve con i relativi sidecar.
Servono stato, `live_reader.last_rejection`, `last_validation_failure`, versioni
osservate/supportate, dimensioni, contatori per causa, tentativi di apertura e
riconnessioni. Il codice distingue, per esempio, layout/versione incompatibili,
publisher non pronto, mapping assente e snapshot Busy/Stale.

La v7.1 accetta il layout Live verificato fino alla versione interna 9. Versioni
future o dimensioni diverse restano incompatibili. Non alterare manualmente gli
header e non reinstallare componenti per ottenere artificialmente Ready.

## 1. Mixed breve, soltanto dopo il preflight riuscito

- Registra **due giri puliti** offline con UDP e Live disponibili.
- Salva ed esporta. Conserva tutti i segmenti, manifest, `.run.json`,
  `.diagnostics.json` e report esportato della stessa cattura.
- Verifica aumento di `fusion_succeeded`, stato analitico Mixed e campi con
  provenienza Swofty effettivamente osservata. Due mapping connessi non bastano.
- UID, cronometro e attività giro EA devono mantenere il dominio EA. Nessuna
  cucitura al clock Swofty durante pausa o silenzio UDP.

Esito atteso: contributi Live reali e fusione conservativa; nessun dato mancante
completato artificialmente. Se i predicati di identità non sono soddisfatti,
conserva il motivo di rifiuto invece di cambiare soglie.

## 2. FLBK mirato, UDP-only, Canada

Usa lo stesso tratto del Test A, conservando configurazione e modalità note:

1. Un giro pulito.
2. Un giro con un Flashback.
3. Un giro con due Flashback.
4. Un giro pulito successivo.

Annota giro e momento di ogni azione. Non effettuare restart durante questa
prova: consente il confronto con l'azione realmente eseguita.

Controlla eventi FLBK, target, timeline, `supported_rollbacks` e
`unresolved_rollbacks`. Quando il gioco azzera anche i contatori, controlla
`flashback_counter_resets` e `last_counter_reset.kind=FlashbackTargetMatched`.
I giri con FLBK devono restare esclusi dai riferimenti prestazionali; il giro
pulito successivo deve poter essere valutato con i normali requisiti.

`restarts` rimane un contatore storico basato su silenzio e regressione dei
contatori. `unclassified_counter_resets` segnala i reset senza target FLBK
compatibile: non certifica un comando Restart dell'utente.

## 3. Export A/B, senza giri completi

1. Registra una breve A con dati. Stop & Save; attendi Saved. Esporta e conserva
   Capture ID, percorso e report.
2. Registra una breve B. Controlla che Capture ID sia diverso.
3. Stop & Save B. Durante Saving/Finalizing l'export UI resta disabilitato;
   una richiesta già in coda deve attendere la finalizzazione della stessa B.
4. Appena disponibile, esporta B e ripeti l'export. Entrambi i report devono
   contenere il Capture ID di B e l'associazione alla sua registrazione.
5. Confronta `capture_identity`, `analysis_build` ed `export`: build recorder,
   build analisi ed esportatore hanno ruoli distinti. Timestamp/export path
   possono cambiare fra esportazioni dello stesso Capture ID.

Non usare il nome temporale del file esportato come identità della sessione.
In caso di errore di salvataggio conserva l'errore: il report precedente non
deve apparire come risultato della nuova cattura.

## 4. Ripresa selettiva del piano precedente

Valuta prima 0–3. Soltanto dopo, riprendi le prove ancora aperte del
[piano v7](RIE_V7_REAL_WORLD_TEST_PLAN.md): UDP verso Swofty mediante Reset
acquisition, cold start e giri Swofty-only, Recorder Automatic, interruzione
controllata, gara online UDP-only, endurance offline e circuiti modded.
Reset acquisition va usato con recorder fermo. Nessuna richiesta di ripetere
indiscriminatamente le sessioni già riuscite.

FPS e frametime richiedono misure reali comparabili. I benchmark sintetici e
gli smoke Win32 non misurano il loro impatto sul gioco.

## Materiale da conservare

Per ciascuna prova conserva la registrazione completa, tutti i segmenti e i
sidecar, il report esportato e una breve annotazione indipendente delle azioni.
Se disponibile, conserva anche la registrazione video già prevista dal piano
v7. Non rinominare o sovrascrivere gli originali per correggere un'associazione.

Riferimenti: [report hotfix](RIE_V7_1_HOTFIX_REPORT.md),
[gate v7.1](RIE_V7_1_VALIDATION_GATE.json). Un esito locale positivo non equivale
a `VERIFIED_REAL`; il passaggio alla Fase 2 richiede la decisione dell'utente.
