# Secret management

No secrets in source, examples, logs or Graphify. Future credentials use DPAPI or equivalent OS-backed storage under user identity, subject to compatibility testing. Rotate, revoke and minimize scopes. Never send secrets to model context. CI secret-pattern checks are useful but cannot prove absence of every secret.
