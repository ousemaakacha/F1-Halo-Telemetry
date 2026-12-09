# Requisiti dei dati RIE

## Estensioni additive v6 — 9 dicembre 2026

Schema Frame/recording resta v2. `extra.routing` opzionale dichiara sorgenti HUD e
timing, contesto EA trattenuto e capacità del percorso; assente nei file storici
significa sconosciuto. La disponibilità osservata è separata nel report.
`extra.network_game` e `extra.telemetry_public[24]` sono Channel EA indipendenti:
Session 2 s, Participants 10 s, sorgente/frame/età originali. Privacy sconosciuta,
slot inattivo o valore non documentato resta `None`. Restricted riguarda famiglie
private degli avversari in rete; non rende indisponibili i propri dati ricevuti,
né trasforma dati degli avversari assenti in zero. Public non prova ricezione.

Il report conserva `acquisition` cumulativa per epoca e aggiunge
`acquisition_window`: Start/Stop, baseline/finale campionati e delta soltanto
senza reset/wrap/cambio epoca. Non sono confini esatti di ammissione raw.
`capture` resta il conteggio fisico del recorder. `RejectionEvent` aggiunge
regola/prerequisito ed evidenza con identità, clock, canali e provenienza.
Nessuna promozione di validità deriva da queste estensioni. Gli originali non
vengono migrati o riscritti. [Report v6](RIE_STABILIZATION_REPORT.md).

## Contratto corrente v2

Frame conserva `captured_us` monotono e Context con sorgente, epoca, UID,
generazione, timeline, vettura, formato, stagione e pista. Un Channel conserva
sorgente, frame e `age_us`; ricezione = `captured_us - age_us`. L'UTC del manifest
serve alla provenienza, non sincronizza gioco, video, UDP o Live.

`extra.udp_packet_game_time_s` conserva il clock dell'ultimo pacchetto EA accettato
per ciascun ID/slot. Non è un clock Live. Il clock globale dell'header può
appartenere a un pacchetto più recente di quello del canale. L'assenza del clock
per pacchetto nelle catture v1 rimane esplicita.

Gruppi rapidi, sessione/danni/setup, History e partecipanti hanno scadenze proprie.
Associare input a Lap Data richiede stessa sorgente/frame e identità/timeline,
età entro 250 ms e scarto ricezione entro 50 ms di default. Buffer di 64 campioni,
senza abbinamenti Live/EA o estrapolazioni. La diagnostica distingue osservazioni,
stamp unici, duplicati, associazioni dirette/tardive, motivi, età, intervalli e
scarti dei clock disponibili. Deduplicazione su 64 stamp per canale, con reset
di identità per contesto. Un contatore sorgente distinto non certifica
indipendenza statistica o nuova misura fisica di ogni campo. I gruppi lenti
non vengono classificati come input rapidi disallineati.

History distingue Provisional, Confirmed e Invalidated. In gara usa l'indice
giro; in TT con contatore fisso usa solo un tempo esatto univoco ricevuto dopo
la conclusione. Abbinamento ambiguo o tempo zero non dimostrano validità o
invalidità. L'invalidazione associata è latched e revoca riferimento e risultati
dipendenti, anche nel replay. Il giro corrente incompleto resta escluso.

I riferimenti restano nella stessa sessione/modalità/timeline. Setup, meteo,
mescola effettiva e TC/ABS osservati separano i confronti; cambi noti nel giro
escludono la comparazione. Fuel, età gomme, temperature, altre assistenze e dati
assenti richiedono ancora verifica indipendente. Nessuna equivalenza fisica o
causalità dichiarata, né importazione automatica fra sessioni.

Le estensioni opzionali sono nella [matrice](DATA_CAPABILITIES.md). Unità: metri,
m/s, ms, rad, rad/s, g verificati, kg, J, °C, PSI, percentuali e pedali 0–1.
Int16 G 2026 e wheel speed di unità non provata restano nativi. Dati non finiti,
età impossibili, indici/array e versioni sconosciute vengono respinti.

Lettura schemi 1 e 2: `extra` assente migra a canali indisponibili. Il framing
binario rimane compatibile. Le registrazioni nuove hanno ID/indice segmento,
manifest v2, opzioni/configurazione, versione/impronta del produttore. Tutti
i segmenti dichiarati servono alla completezza. Checksum/impronte rilevano
errori accidentali, senza autenticare un'origine reale. UDP non certifica l'origine.

Replay normalizzato e `reparse-udp` sono distinti: il secondo riesegue parser,
stato e adapter sul clock registrato, senza riprodurre mapping Swofty, peer,
eventi OS o cadenza originale delle pubblicazioni. Il recupero input usa solo
raw EA associabili esattamente; dati mai registrati non sono recuperabili.
Nessun invio cloud. Requisiti più restrittivi: [DRIVING_COACH_V1](DRIVING_COACH_V1.md).

## Requisiti iniziali v1, conservati come riferimento storico

Ogni osservazione conserva tempo monotono della cattura in microsecondi, identità e contesto. Ogni canale conserva sorgente, frame e anzianità. I nomi includono le unità: metri, secondi, millisecondi, m/s; pedali normalizzati 0–1. Gli input vengono convertiti dalle unità della sorgente senza attribuire loro una precisione aggiuntiva.

Per un giro confrontabile servono: circuito e lunghezza, cronometro e validità del giro, distanza monotona, inizio e fine osservati, stato di guida e assenza di interruzioni. Input e posizione sono canali facoltativi: la loro assenza non si sostituisce con zeri. Per ricostruire la traiettoria servono più giri validi con coordinate coerenti.

UID, sorgente, generazione, timeline, formato, vettura e identità del tracciato impediscono contaminazioni. Team e mescola sono conservati quando disponibili. Setup, assistenze, carburante in kg, usura per campione e condizioni complete non sono ancora nel contratto normalizzato iniziale: non si dichiara equivalenza fisica fra giri.

I dati raw permettono di recuperare altri campi in un successivo decoder, senza inventarli. Il file è locale e non viene inviato a servizi esterni. Il formato e lo schema sono versionati. Dati non finiti, indici fuori intervallo, lunghezze eccessive e versioni sconosciute vengono respinti all'importazione.

L'identità della vettura è specifica della sorgente: indice EA per UDP/misto,
vehicle ID Live per Swofty-only. Lo slot compatto 0 usato dagli HUD Swofty non
viene presentato come un participant index EA o come il vero vehicle ID.
