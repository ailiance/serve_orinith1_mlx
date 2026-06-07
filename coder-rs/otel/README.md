<!-- Documentation détaillée : ../docs/crates/coder-otel.md -->

# coder-otel

Couche d'observabilité OpenTelemetry du workspace Coder.

Pour la documentation complète (architecture, inventaire des symboles,
diagrammes, points d'attention), voir
[`docs/crates/coder-otel.md`](../docs/crates/coder-otel.md).

## En bref

- **`OtelProvider`** — câble les providers SDK (logs, traces, métriques) depuis
  un `OtelSettings` et expose les layers `tracing_subscriber`.
- **`SessionTelemetry`** — émetteur d'événements métier enrichis avec les
  métadonnées de session (conversation, modèle, origine, auth…).
- **`MetricsClient`** — compteurs, histogrammes et timers OTLP avec validation
  des noms/tags, exporteur in-memory pour les tests.
- **Helpers W3C trace context** — extraction, injection et propagation du
  contexte de trace entre processus.

## Exporteurs supportés

| Exporteur | Transport | Usage |
|-----------|-----------|-------|
| `OtelExporter::None` | — | Désactivé |
| `OtelExporter::Statsig` | OTLP/HTTP JSON | Métriques Coder-interne (désactivé en debug) |
| `OtelExporter::OtlpGrpc` | gRPC Tonic | Backends OTLP gRPC (avec mTLS optionnelle) |
| `OtelExporter::OtlpHttp` | HTTP binaire ou JSON | Backends OTLP HTTP (avec mTLS optionnelle) |

## Démarrage rapide

```rust
use coder_otel::{OtelProvider, OtelSettings, OtelExporter};
use tracing_subscriber::prelude::*;

let settings = OtelSettings {
    environment: "production".to_string(),
    service_name: "coder-cli".to_string(),
    service_version: env!("CARGO_PKG_VERSION").to_string(),
    coder_home: std::path::PathBuf::from("/tmp"),
    exporter: OtelExporter::None,
    trace_exporter: OtelExporter::OtlpGrpc {
        endpoint: "https://otlp.example.com:4317".to_string(),
        headers: std::collections::HashMap::new(),
        tls: None,
    },
    metrics_exporter: OtelExporter::Statsig,
    runtime_metrics: false,
    span_attributes: std::collections::BTreeMap::new(),
    tracestate: std::collections::BTreeMap::new(),
};

if let Some(provider) = OtelProvider::from(&settings)? {
    tracing_subscriber::registry()
        .with(provider.logger_layer())
        .with(provider.tracing_layer())
        .init();
}
```

## Arrêt propre

`OtelProvider` implémente `Drop` (flush best-effort). Pour un flush déterministe :

```rust
provider.shutdown();
```
