// CatalogBench/CatalogBenchError.swift
//
// The error a timed validation throws when its result drifts.

enum CatalogBenchError: Error { case validationDrift(String) }
