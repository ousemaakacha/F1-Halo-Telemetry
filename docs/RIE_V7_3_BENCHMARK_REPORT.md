# RIE v7.3 — confronto benchmark

Sette benchmark PASS, sei preesistenti più storage. Esecuzioni sequenziali per
le misure; EXE v7.2 originali conservati. CPU, cache e carico desktop non sono
controllati: variazioni non dimostrano causalità. Tutti i valori, parametri,
distribuzioni, hash EXE, log e misure receiver/render sono nel
[JSON completo](RIE_V7_3_BENCHMARK_COMPARISON.json).

I benchmark coprono Engine/normalizzazione/serializzazione/pipeline, allocazioni
Rust, recorder/sync/rotazione/replay e Stop correlato a Command ID, sorgenti,
parser, relay UDP e catalogo/ledger storage. Dati sintetici; nessuna misura FPS
del gioco o latenza ottica. Byte logici non sono cluster fisici. Heap richiesto
esclude OS/COM/GPU; JSON catalogo non è memoria residente. Stop→Saved include
verifica e sidecar, mentre presa in carico termina all'ingresso del worker.

## Medie, memoria e controlli

| Caso | Metrica/unità | v7.2 | v7.3 |
| --- | --- | --- | --- |
| intelligence/engine | mean_ns_per_frame | 1444.0 | 794.0 |
| intelligence/report_with_track_us | mean_us | 480 | 91 |
| intelligence/normalize_snapshot | mean_ns | 481.7 | 398.5 |
| intelligence/serialize_observation | mean_ns | 1916.8 | 1120.5 |
| intelligence/pass_through | mean_pipeline_ms | 0.0 | 0.0 |
| intelligence/pass_through | mean_replay_ms | 0.0 | 0.0 |
| intelligence/analysis_and_report | mean_pipeline_ms | 1.389 | 0.736 |
| intelligence/analysis_and_report | mean_replay_ms | 0.0 | 0.0 |
| intelligence/raw_recorder_only | mean_pipeline_ms | 7.857 | 5.648 |
| intelligence/raw_recorder_only | mean_replay_ms | 9.366 | 4.884 |
| intelligence/normalized_recorder_only | mean_pipeline_ms | 7.432 | 5.65 |
| intelligence/normalized_recorder_only | mean_replay_ms | 12.755 | 7.945 |
| intelligence/analysis_raw_normalized_report | mean_pipeline_ms | 14.86 | 11.185 |
| intelligence/analysis_raw_normalized_report | mean_replay_ms | 14.909 | 8.534 |
| intelligence_allocations/engine_801_frames | peak_live_requested_bytes | 174939 | 174939 |
| intelligence_allocations/engine_801_frames | remaining_bytes | 0 | 0 |
| intelligence_allocations/report_with_track | peak_live_requested_bytes | 94796 | 94796 |
| intelligence_allocations/report_with_track | remaining_bytes | 0 | 0 |
| intelligence_allocations/serialize_one_frame | peak_live_requested_bytes | 2048 | 2048 |
| intelligence_allocations/serialize_one_frame | remaining_bytes | 0 | 0 |
| recording/single_segment | mean_write_ms | 28.314 | 21.246 |
| recording/single_segment | mean_replay_ms | 11.03 | 4.052 |
| recording/forced_rotation | mean_write_ms | 142.57 | 181.841 |
| recording/forced_rotation | mean_replay_ms | 25.399 | 5.777 |
| recording/long_simulated_session | mean_write_ms | 465.417 | 446.86 |
| recording/long_simulated_session | mean_replay_ms | 140.713 | 79.818 |
| recording/command_run_0 | worker_takeup_us | — | 39 |
| recording/command_run_0 | stop_saved_us | — | 11836 |
| recording/command_run_1 | worker_takeup_us | — | 6 |
| recording/command_run_1 | stop_saved_us | — | 10953 |
| recording/command_run_2 | worker_takeup_us | — | 5 |
| recording/command_run_2 | stop_saved_us | — | 11298 |
| sources/parse_official | mean_ns | 23.5 | 29.5 |
| sources/parse_live | mean_ns | 438.6 | 299.8 |
| sources/normalize_live | mean_ns | 306.7 | 259.5 |
| sources/waiting | mean_ns | 288.4 | 194.2 |
| sources/waiting_hud_and_analysis | mean_ns | 813.3 | 470.4 |
| sources/udp_only | mean_ns | 257.5 | 206.0 |
| sources/udp_only_hud_and_analysis | mean_ns | 650.4 | 529.9 |
| sources/swofty_only | mean_ns | 588.2 | 425.3 |
| sources/swofty_only_hud_and_analysis | mean_ns | 1024.5 | 713.0 |
| sources/mixed | mean_ns | 745.3 | 532.0 |
| sources/mixed_hud_and_analysis | mean_ns | 1237.2 | 838.7 |
| parser/parser | mean_ns | 67.24 | 48.13 |
| gateway/64 | mean_us | 20.844 | 14.44 |
| gateway/64 | output_errors | 0 | 0 |
| gateway/1448 | mean_us | 21.784 | 14.8 |
| gateway/1448 | output_errors | 0 | 0 |
| gateway/4096 | mean_us | 20.803 | 14.798 |
| gateway/4096 | output_errors | 0 | 0 |
| storage/catalog_20_captures | peak_live_requested_bytes | — | 404810 |
| storage/catalog_20_captures | remaining_bytes | — | 0 |
| storage/catalog_scan | mean_ms | — | 18.943 |
| storage/archive_guard | mean_ns | — | 26.973 |

## Demo nativa

Un Halo, 60 Hz configurati, 12 s per versione, nessun gioco controllato;
registrazione Disabled. Inventario reale in sola lettura abilitato nella nuova
versione. Nessuna altra validazione pesante avviata durante queste due misure.

| Metrica | v7.2 | v7.3 |
| --- | --- | --- |
| draw_cpu_ms_p50 | 2.5296 | 2.5456 |
| draw_cpu_ms_p95 | 3.0176 | 3.0364 |
| frame_interval_ms_p95 | 17.081699999999998 | 17.0646 |
| frame_interval_ms_p99 | 17.135399999999997 | 17.171300000000002 |
| gpu_ms_p95 | 6.371328 | 6.025216 |
| process_cpu_percent | 1.7576336314841026 | 1.9854864600874444 |
| working_set_bytes | 70348800 | 73580544 |
| presentation_failures | 0 | 0 |

## Scansione reale e correzione misurata

205 file, 19 gruppi, stesso totale 13858596331 B: letture File non
bufferizzate 19.870,001 ms; revisione consegnata 144.072 ms.
Il vecchio candidato superava la freshness 15 s e non viene consegnato.
BufReader mantiene parser, bounds e verifiche. La misura attuale su 20 gruppi
sintetici è 18.943 ms medi su 10 scansioni;
guardia 26.973 ns. Nessuna promessa di
overhead nullo o di equivalenza a prestazioni reali in gioco.
