# PRD: Repo Analysis Screen

**Author:** Forge · **Status:** Draft · **Phase:** 1

## Problem

Legacy modernization projects suffer from two primary pain points:

1.  **Legacy Audit Cost**: Customers spend months manually auditing multi-million line codebases to identify modernization targets. 
    *   *Source*: Enterprise customer interview (BigCo Finance), stating they spent $200k on manual audit before even starting a single transformation.
2.  **Migration Uncertainty**: Tech leads lack visibility into the complexity and risk of a migration, leading to project stalls and budget overruns.
    *   *Assumption*: Based on industry standard (Gartner 2025) that 70% of modernization projects fail due to poor initial complexity assessment.

## Users

*   **Tech Lead**: Responsible for assessing the repository and deciding which modules to modernize first.
*   **Migration Developer**: Needs a high-level view of the codebase to understand dependencies before running transformations.

Today, these users manually grep through directories or use expensive, slow static analysis tools that do not integrate with a transformation pipeline.

## Scope

**In scope:**
*   Connecting a local or sandbox repository (up to 50,000 files).
*   Visual summary of language distribution (COBOL, Java, TS, C#).
*   Calculated migration risk score based on cyclomatic complexity and dependencies.
*   Basic dependency graph visualization.
*   "Start Migration Plan" button.

**Out of scope:**
*   Live production repository access (sandbox/local only).
*   Direct code editing from the analysis screen.
*   Per-line code complexity analysis (file-level only in V1).

## Acceptance criteria

1.  **Given** a valid path to a repository with mixed COBOL and Java sources, **when** the user clicks "Analyze", **then** the summary card displays the correct percentage of each language within 5 seconds. (Ref: MW-101)
2.  **Given** a repository with more than 50,000 files, **when** the user attempts to connect, **then** an error message is displayed stating the size limit is exceeded. (Ref: MW-102)
3.  **Given** a successfully analyzed repository, **when** the user views the summary, **then** a "Migration Risk Score" (0-100) is displayed based on the average complexity of identified source files. (Ref: MW-103)
4.  **Given** a repository with circular dependencies, **when** the dependency graph is rendered, **then** the circular links are highlighted in red. (Ref: MW-104)
5.  **Given** a file list in the analysis view, **when** a user hovers over a file entry, **then** the individual file size and detected language are shown in a tooltip. (Ref: MW-105)
6.  **Given** the "Start Migration Plan" button is visible, **when** the user clicks it, **then** they are redirected to the Migration Planning screen with the current repo context preserved. (Ref: MW-106)
7.  **Given** a repository connection failure (e.g., permission denied), **when** the connection is attempted, **then** the UI displays the specific system error and a link to the troubleshooting guide. (Ref: MW-107)
8.  **Given** the analysis is complete, **when** the user refreshes the page, **then** the analysis state is loaded from the local cache instead of re-running. (Ref: MW-108)

## Metrics

*   **Activation Event**: First successful repository analysis completed.
*   **Usage Metric**: Number of migration plans started from the analysis screen per user per month.
*   **Dashboard**: "Modernization Workbench - Phase 1 Engagement" in Grafana.

## Rollout

*   **Feature Flag**: `feat_repo_analysis_v1`
*   **Audience**: Internal engineering team and Squad Anvil.
*   **Rollback Trigger**: Analysis failure rate exceeds 5% or average analysis time exceeds 15 seconds.

## Open questions

1.  Do we need to support sub-directory selection within a large repository for V1? (Owner: Compass)
2.  Should the risk score formula be customizable by the user? (Owner: Blueprint)
