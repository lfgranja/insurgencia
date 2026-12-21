# Implementation Plan: roteiro de teste em rede (125)

**Branch:** `125-roteiro-rede` | **Date:** 2026-12-21 | **Spec:** `specs/125-roteiro-rede/spec.md`

## Summary

Criar `docs/ROTEIRO-TESTE-REDE.md` com os cenários 1-4 e o gate, mais artefatos SDD. Sem código.

## Technical Context

**Language/Version**: n/a (documento) · **Dependencies**: nenhuma nova · **Testing**: gate existente · **Constraints**: comandos reais do head · **Scale/Scope**: 1 documento

## Constitution Check

Sem regra nova. PASS.

## Design

- Documento com pré-requisitos, cenários (loopback 1, 2 jogadores, LAN, aceite), gate e o que não cobre.
- Comandos lidos de `crates/servidor/examples/` e do cliente no head.

## Project Structure

```text
docs/ROTEIRO-TESTE-REDE.md
specs/125-roteiro-rede/
.specify/validations/roteiro-rede/
.specify/releases/roteiro-rede/
```
