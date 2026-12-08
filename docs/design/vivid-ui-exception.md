# Design system exception: canon's public screens do not use @vivid/ui

canon's website (`packages/website`) and dashboard (`packages/dashboard`) keep their own colour tokens instead of the house design system `@vivid/ui`. This note records the exception, the reason for it, and the condition that ends it.

## Decision

The exception was decided on guillotine ticket #509 on 2026-12-08. The secretariat approved the recommended option provisionally, under journey's standing rule for decisions that do not delete or retire anything.

## Why

- canon is a public open-source tool. Its npm packages are built and published from public GitHub-hosted runners.
- `@vivid/ui` is published only to the company's private registry. A public runner cannot install it, so a canon build that depends on it would fail for every outside contributor and for canon's own release pipeline.
- Publishing `@vivid/ui` to the public npm registry would expose company design assets. That is a separate decision for the design-system owner and journey, and one conformance cell is not enough reason to make it.

## What stays consistent

- `packages/website/DESIGN.md` is the single source of the website's tokens: the "Checks Panel" palette drawn in the grammar of pull-request checks.
- The dashboard takes its colours from `packages/dashboard/src/style.css`. A colour change is made there and nowhere else.

## When the exception ends

The exception ends if `@vivid/ui` is published to a public registry. canon then adopts its latest release and tokens in one change, and this note is deleted in that change.
