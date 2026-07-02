# Squelettes de test — Rust / PostgreSQL (sqlx) / HTMX (axum)

Référence pour les PHASES 2 & 3. Gherkin sert de **spec** : chaque scénario est
recopié en commentaire au-dessus du test, et son `Given/When/Then` structure le
corps en `Arrange / Act / Assert`.

```
Given  →  Arrange  (préparer l'état : insérer en base, monter le Router)
When   →  Act      (envoyer la requête / appeler la fonction)
Then   →  Assert   (vérifier le fragment HTML, le statut, l'en-tête HX-*, l'état)
```

## Dépendances de dev typiques

```toml
[dev-dependencies]
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
tower = { version = "0.5", features = ["util"] }   # ServiceExt::oneshot
http-body-util = "0.1"                              # collect() du body
sqlx = { version = "0.8", features = ["runtime-tokio", "postgres", "macros", "migrate"] }
```

Pour `#[sqlx::test]` : définir `DATABASE_URL` (utilisateur autorisé à créer des
bases) dans `.env`. Le macro crée une base isolée par test, joue les migrations
de `./migrations`, injecte un `PgPool`, et nettoie après.

---

## Boucle EXTERNE — test d'acceptation d'un handler HTMX

Le handler renvoie un **fragment HTML** (HTMX remplace une portion du DOM). On
monte le `Router`, on envoie une requête via `oneshot`, on asserte sur le corps.

```rust
// tests/acceptance/retrait.rs  (ou dans #[cfg(test)] mod tests à côté du handler)
use axum::{body::Body, http::{Request, StatusCode}};
use http_body_util::BodyExt;     // .collect()
use tower::ServiceExt;           // .oneshot()
use sqlx::PgPool;

// Feature: Retrait au distributeur
// Scenario: Retrait inférieur au solde
//   Given un compte approvisionné de 100 €
//   When je retire 30 €
//   Then la page affiche le nouveau solde de 70 €
#[sqlx::test(fixtures("compte_100"))]
async fn retrait_inferieur_au_solde(pool: PgPool) -> sqlx::Result<()> {
    // Arrange (Given) : la fixture a inséré le compte ; on monte l'app
    let app = build_router(pool);

    // Act (When) : l'utilisateur poste le retrait (formulaire HTMX)
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/comptes/1/retrait")
                .header("content-type", "application/x-www-form-urlencoded")
                .header("HX-Request", "true")
                .body(Body::from("montant=30"))
                .unwrap(),
        )
        .await
        .unwrap();

    // Assert (Then) : statut OK + fragment HTML contenant le nouveau solde
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let html = std::str::from_utf8(&body).unwrap();
    assert!(html.contains("Solde : 70"), "fragment inattendu : {html}");
    Ok(())
}
```

Astuce HTMX : pour vérifier un déclencheur côté client, asserte sur l'en-tête de
réponse, ex. `response.headers().get("HX-Trigger")`. Pour un refus métier, le
handler peut renvoyer un fragment d'erreur avec un statut adapté (ex. `422`).

Sans base de données, remplace `#[sqlx::test]` par `#[tokio::test]` et construis
le `Router` avec un état en mémoire.

---

## Boucle INTERNE — tests unitaires du domaine (logique pure, sans I/O)

C'est là que vit l'essentiel de la logique. Tests rapides, sans base.

```rust
// src/domain/compte.rs
#[cfg(test)]
mod tests {
    use super::*;

    // dérivé de Scenario: Retrait inférieur au solde
    #[test]
    fn le_debit_diminue_le_solde() {
        let mut compte = Compte::new(100);          // Arrange (Given)
        compte.debiter(30).unwrap();                // Act (When)
        assert_eq!(compte.solde(), 70);             // Assert (Then)
    }

    // dérivé de Scenario: Retrait supérieur au solde
    #[test]
    fn le_debit_est_refuse_si_solde_insuffisant() {
        let mut compte = Compte::new(100);
        let err = compte.debiter(150).unwrap_err();
        assert!(matches!(err, ErreurCompte::SoldeInsuffisant));
        assert_eq!(compte.solde(), 100);            // l'état ne change pas
    }
}
```

Lancer ciblé pendant le cycle : `cargo test le_debit_diminue_le_solde`
Suite complète avant commit : `cargo test`

---

## Couche repository — test d'intégration sqlx

Quand le scénario dépend vraiment de la persistance (requête, contrainte, migration).

```rust
// dérivé du Background: un compte approvisionné de 100 €
#[sqlx::test]
async fn charge_un_compte_par_id(pool: PgPool) -> sqlx::Result<()> {
    // Arrange
    sqlx::query!("INSERT INTO comptes (id, solde) VALUES (1, 100)")
        .execute(&pool).await?;
    let repo = CompteRepository::new(pool);

    // Act
    let compte = repo.par_id(1).await?;

    // Assert
    assert_eq!(compte.solde(), 100);
    Ok(())
}
```

Fixtures réutilisables : place des fichiers SQL dans `./fixtures/` et référence-les
avec `#[sqlx::test(fixtures("compte_100"))]` pour préparer l'état sans le répéter.

---

## Mémo des lancements

| Moment | Commande |
|---|---|
| Pendant un cycle (test ciblé) | `cargo test <nom_du_test>` |
| Tests d'un module | `cargo test domain::compte` |
| Suite complète avant commit | `cargo test` |
| Voir la sortie même si vert | `cargo test -- --nocapture` |
| Avec nextest (si présent) | `cargo nextest run` |

## Anti-patterns spécifiques Rust

- Tester `.unwrap()` partout sans asserter le bon variant d'erreur : préfère
  `matches!(err, ErreurCompte::X)` pour des `Then` précis.
- Mettre toute la logique dans le handler axum : laisse le domaine testable sans
  HTTP ni base (boucle interne rapide), le handler ne fait qu'orchestrer.
- Oublier `--test-threads` / l'isolation : `#[sqlx::test]` isole déjà chaque test
  dans sa propre base, ne partage pas un `PgPool` mutable global entre tests.
