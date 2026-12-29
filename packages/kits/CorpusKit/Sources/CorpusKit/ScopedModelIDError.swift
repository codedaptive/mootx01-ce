// ScopedModelIDError.swift
//
// A raw scoped model ID that does not parse for its expected scope.

public enum ScopedModelIDError: Error, Sendable { case invalid(String) }
