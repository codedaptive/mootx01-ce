// ContainerCentroidError.swift
//
// Why a centroid fold or update refused its input.

public enum ContainerCentroidError: Error, Sendable { case incompatibleSpace, invalidVector }
