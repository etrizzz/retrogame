# Architecture
Dependencies point inward: GTK/CLI → application/domain contracts; SQLite, detectors and runners are adapters. No UI crate owns business rules. Scanning is passive, planning is inspectable and execution is explicitly authorized. External processes are supervised outside the UI thread.
