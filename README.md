# rdsv_crypto

Biblioteca criptográfica da RDSV (Rede Distribuída de Serviços Voluntários).

Contém toda a criptografia pesada exposta ao Elixir como **NIFs** (Native Implemented Functions) via Rustler. Este é o componente mais crítico do ponto de vista de segurança — erros aqui comprometem o anonimato de toda a rede. Auditoria externa é obrigatória antes de qualquer release.

## Módulos

| Módulo | Responsabilidade |
|--------|-----------------|
| `coconut` | Credenciais anônimas threshold: emissão cega, agregação, verificação ZK, selective disclosure |
| `zkp` | Provas zero-knowledge via arkworks (Groth16/Marlin) |
| `hashing` | BLAKE3 para hashing rápido e paralelizável |
| `kdf` | Argon2id para derivação de chaves resistente a GPU/ASIC |
| `sphinx` | Pacotes Sphinx para comunicação anônima entre nós (Fase 3) |

## Stack

- Rust (biblioteca compilada como `cdylib`)
- arkworks-rs — Framework ZKP modular
- coconut-rs — Credenciais anônimas threshold
- BLAKE3 — Hashing
- Argon2id — KDF
- sphinx-packet — Pacotes Sphinx
- Rustler — Bridge Rust → Elixir NIF

## Estrutura

```
rdsv_crypto/
├── native/rdsv_crypto/
│   ├── src/
│   │   ├── lib.rs
│   │   ├── coconut.rs
│   │   ├── zkp.rs
│   │   ├── hashing.rs
│   │   ├── kdf.rs
│   │   └── sphinx.rs
│   └── Cargo.toml
├── lib/
│   └── rdsv_crypto.ex
├── test/
├── mix.exs
└── README.md
```

## Propriedades dos Módulos

Todos os módulos são **stateless** — recebem input, retornam output, sem estado interno. Isso torna as NIFs seguras: um panic no Rust não derruba o BEAM.

## Status

Esqueleto inicial. Spike técnico do módulo Coconut priorizado na Fase 1.
