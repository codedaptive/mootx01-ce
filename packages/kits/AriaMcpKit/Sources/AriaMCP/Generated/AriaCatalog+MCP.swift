extension AriaCatalog {
    static let mcpJSON = ##"""
{
  "operations": [
    {
      "description": "Mark one memory as user-confirmed.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "confirm_memory",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "memory_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [
          "memory_id"
        ],
        "type": "object"
      },
      "intents": [
        "mark one memory as user-confirmed"
      ],
      "name": "moot_confirm_memory",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {},
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_confirm_memory"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Traverse the bounded authorized connection graph from one memory.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "connection_map",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "depth": {
            "minimum": 1,
            "type": "integer"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "memory_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [
          "memory_id"
        ],
        "type": "object"
      },
      "intents": [
        "Traverse the bounded authorized connection graph from one memory."
      ],
      "name": "moot_connection_map",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "edges": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "from_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "kind": {
                      "type": "string"
                    },
                    "lifecycle": {
                      "enum": [
                        "active",
                        "proposed",
                        "superseded",
                        "withdrawn"
                      ],
                      "type": "string"
                    },
                    "to_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "tunnel_id": {
                      "format": "uuid",
                      "type": "string"
                    }
                  },
                  "required": [
                    "tunnel_id",
                    "kind",
                    "lifecycle"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "edges"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_connection_map"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "List authorized proposed connections awaiting review.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "connection_proposals",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          }
        },
        "type": "object"
      },
      "intents": [
        "List authorized proposed connections awaiting review."
      ],
      "name": "moot_connection_proposals",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "edges": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "from_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "kind": {
                      "type": "string"
                    },
                    "lifecycle": {
                      "enum": [
                        "active",
                        "proposed",
                        "superseded",
                        "withdrawn"
                      ],
                      "type": "string"
                    },
                    "to_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "tunnel_id": {
                      "format": "uuid",
                      "type": "string"
                    }
                  },
                  "required": [
                    "tunnel_id",
                    "kind",
                    "lifecycle"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "edges"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_connection_proposals"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Find authorized connections adjacent to one memory.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "connection_search",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "direction": {
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "memory_id": {
            "format": "uuid",
            "type": "string"
          },
          "relationship": {
            "type": "string"
          }
        },
        "required": [
          "memory_id"
        ],
        "type": "object"
      },
      "intents": [
        "Find authorized connections adjacent to one memory."
      ],
      "name": "moot_connection_search",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "edges": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "from_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "kind": {
                      "type": "string"
                    },
                    "lifecycle": {
                      "enum": [
                        "active",
                        "proposed",
                        "superseded",
                        "withdrawn"
                      ],
                      "type": "string"
                    },
                    "to_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "tunnel_id": {
                      "format": "uuid",
                      "type": "string"
                    }
                  },
                  "required": [
                    "tunnel_id",
                    "kind",
                    "lifecycle"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "edges"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_connection_search"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Query a dataset with a strict typed predicate.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "dataset_query",
      "input_schema": {
        "$defs": {
          "datasetPredicate": {
            "oneOf": [
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq",
                      "lt",
                      "lte",
                      "gt",
                      "gte"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": [
                      "string",
                      "integer",
                      "number"
                    ]
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": "boolean"
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "is_null",
                      "is_not_null"
                    ],
                    "type": "string"
                  }
                },
                "required": [
                  "col",
                  "op"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "and": {
                    "items": {
                      "$ref": "#/$defs/datasetPredicate2"
                    },
                    "maxItems": 128,
                    "minItems": 1,
                    "type": "array"
                  }
                },
                "required": [
                  "and"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "or": {
                    "items": {
                      "$ref": "#/$defs/datasetPredicate2"
                    },
                    "maxItems": 128,
                    "minItems": 1,
                    "type": "array"
                  }
                },
                "required": [
                  "or"
                ],
                "type": "object"
              }
            ]
          },
          "datasetPredicate2": {
            "oneOf": [
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq",
                      "lt",
                      "lte",
                      "gt",
                      "gte"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": [
                      "string",
                      "integer",
                      "number"
                    ]
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": "boolean"
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "is_null",
                      "is_not_null"
                    ],
                    "type": "string"
                  }
                },
                "required": [
                  "col",
                  "op"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "and": {
                    "items": {
                      "$ref": "#/$defs/datasetPredicate3"
                    },
                    "maxItems": 128,
                    "minItems": 1,
                    "type": "array"
                  }
                },
                "required": [
                  "and"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "or": {
                    "items": {
                      "$ref": "#/$defs/datasetPredicate3"
                    },
                    "maxItems": 128,
                    "minItems": 1,
                    "type": "array"
                  }
                },
                "required": [
                  "or"
                ],
                "type": "object"
              }
            ]
          },
          "datasetPredicate3": {
            "oneOf": [
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq",
                      "lt",
                      "lte",
                      "gt",
                      "gte"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": [
                      "string",
                      "integer",
                      "number"
                    ]
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": "boolean"
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "is_null",
                      "is_not_null"
                    ],
                    "type": "string"
                  }
                },
                "required": [
                  "col",
                  "op"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "and": {
                    "items": {
                      "$ref": "#/$defs/datasetPredicate4"
                    },
                    "maxItems": 128,
                    "minItems": 1,
                    "type": "array"
                  }
                },
                "required": [
                  "and"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "or": {
                    "items": {
                      "$ref": "#/$defs/datasetPredicate4"
                    },
                    "maxItems": 128,
                    "minItems": 1,
                    "type": "array"
                  }
                },
                "required": [
                  "or"
                ],
                "type": "object"
              }
            ]
          },
          "datasetPredicate4": {
            "oneOf": [
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq",
                      "lt",
                      "lte",
                      "gt",
                      "gte"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": [
                      "string",
                      "integer",
                      "number"
                    ]
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": "boolean"
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "is_null",
                      "is_not_null"
                    ],
                    "type": "string"
                  }
                },
                "required": [
                  "col",
                  "op"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "and": {
                    "items": {
                      "$ref": "#/$defs/datasetPredicate5"
                    },
                    "maxItems": 128,
                    "minItems": 1,
                    "type": "array"
                  }
                },
                "required": [
                  "and"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "or": {
                    "items": {
                      "$ref": "#/$defs/datasetPredicate5"
                    },
                    "maxItems": 128,
                    "minItems": 1,
                    "type": "array"
                  }
                },
                "required": [
                  "or"
                ],
                "type": "object"
              }
            ]
          },
          "datasetPredicate5": {
            "oneOf": [
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq",
                      "lt",
                      "lte",
                      "gt",
                      "gte"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": [
                      "string",
                      "integer",
                      "number"
                    ]
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": "boolean"
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "is_null",
                      "is_not_null"
                    ],
                    "type": "string"
                  }
                },
                "required": [
                  "col",
                  "op"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "and": {
                    "items": {
                      "$ref": "#/$defs/datasetPredicate6"
                    },
                    "maxItems": 128,
                    "minItems": 1,
                    "type": "array"
                  }
                },
                "required": [
                  "and"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "or": {
                    "items": {
                      "$ref": "#/$defs/datasetPredicate6"
                    },
                    "maxItems": 128,
                    "minItems": 1,
                    "type": "array"
                  }
                },
                "required": [
                  "or"
                ],
                "type": "object"
              }
            ]
          },
          "datasetPredicate6": {
            "oneOf": [
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq",
                      "lt",
                      "lte",
                      "gt",
                      "gte"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": [
                      "string",
                      "integer",
                      "number"
                    ]
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": "boolean"
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "is_null",
                      "is_not_null"
                    ],
                    "type": "string"
                  }
                },
                "required": [
                  "col",
                  "op"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "and": {
                    "items": {
                      "$ref": "#/$defs/datasetPredicate7"
                    },
                    "maxItems": 128,
                    "minItems": 1,
                    "type": "array"
                  }
                },
                "required": [
                  "and"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "or": {
                    "items": {
                      "$ref": "#/$defs/datasetPredicate7"
                    },
                    "maxItems": 128,
                    "minItems": 1,
                    "type": "array"
                  }
                },
                "required": [
                  "or"
                ],
                "type": "object"
              }
            ]
          },
          "datasetPredicate7": {
            "oneOf": [
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq",
                      "lt",
                      "lte",
                      "gt",
                      "gte"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": [
                      "string",
                      "integer",
                      "number"
                    ]
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": "boolean"
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "is_null",
                      "is_not_null"
                    ],
                    "type": "string"
                  }
                },
                "required": [
                  "col",
                  "op"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "and": {
                    "items": {
                      "$ref": "#/$defs/datasetPredicate8"
                    },
                    "maxItems": 128,
                    "minItems": 1,
                    "type": "array"
                  }
                },
                "required": [
                  "and"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "or": {
                    "items": {
                      "$ref": "#/$defs/datasetPredicate8"
                    },
                    "maxItems": 128,
                    "minItems": 1,
                    "type": "array"
                  }
                },
                "required": [
                  "or"
                ],
                "type": "object"
              }
            ]
          },
          "datasetPredicate8": {
            "oneOf": [
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq",
                      "lt",
                      "lte",
                      "gt",
                      "gte"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": [
                      "string",
                      "integer",
                      "number"
                    ]
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "eq",
                      "neq"
                    ],
                    "type": "string"
                  },
                  "val": {
                    "type": "boolean"
                  }
                },
                "required": [
                  "col",
                  "op",
                  "val"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "col": {
                    "minLength": 1,
                    "type": "string"
                  },
                  "op": {
                    "enum": [
                      "is_null",
                      "is_not_null"
                    ],
                    "type": "string"
                  }
                },
                "required": [
                  "col",
                  "op"
                ],
                "type": "object"
              }
            ]
          }
        },
        "additionalProperties": false,
        "properties": {
          "columns": {
            "items": {
              "minLength": 1,
              "type": "string"
            },
            "type": "array"
          },
          "dataset_id": {
            "format": "uuid",
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "maximum": 1000,
            "minimum": 1,
            "type": "integer"
          },
          "order_by": {
            "items": {
              "additionalProperties": false,
              "properties": {
                "col": {
                  "minLength": 1,
                  "type": "string"
                },
                "dir": {
                  "enum": [
                    "asc",
                    "desc"
                  ],
                  "type": "string"
                }
              },
              "required": [
                "col"
              ],
              "type": "object"
            },
            "type": "array"
          },
          "where": {
            "$ref": "#/$defs/datasetPredicate"
          }
        },
        "required": [
          "dataset_id"
        ],
        "type": "object"
      },
      "intents": [
        "Query a dataset with a strict typed predicate."
      ],
      "name": "moot_dataset_query",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "columns": {
                "items": {
                  "type": "string"
                },
                "type": "array"
              },
              "dataset_id": {
                "format": "uuid",
                "type": "string"
              },
              "handle_memory_id": {
                "format": "uuid",
                "type": "string"
              },
              "handle_row_count": {
                "minimum": 0,
                "type": "integer"
              },
              "limit": {
                "maximum": 1000,
                "minimum": 1,
                "type": "integer"
              },
              "rows": {
                "items": {
                  "additionalProperties": {
                    "type": [
                      "string",
                      "integer",
                      "number",
                      "boolean",
                      "null"
                    ]
                  },
                  "properties": {},
                  "required": [],
                  "type": "object"
                },
                "type": "array"
              },
              "rows_returned": {
                "minimum": 0,
                "type": "integer"
              },
              "sensitivity": {
                "enum": [
                  "normal",
                  "elevated",
                  "restricted",
                  "secret"
                ],
                "type": "string"
              },
              "state": {
                "type": "string"
              }
            },
            "required": [
              "dataset_id",
              "handle_memory_id",
              "state",
              "sensitivity",
              "rows_returned",
              "limit",
              "rows"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_dataset_query"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Read summary statistics for one dataset.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "dataset_stats",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "column": {
            "type": "string"
          },
          "dataset_id": {
            "format": "uuid",
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [
          "dataset_id"
        ],
        "type": "object"
      },
      "intents": [
        "Read summary statistics for one dataset."
      ],
      "name": "moot_dataset_stats",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "dataset_id": {
                "format": "uuid",
                "type": "string"
              },
              "handle_memory_id": {
                "format": "uuid",
                "type": "string"
              },
              "stats": {
                "additionalProperties": {
                  "additionalProperties": false,
                  "properties": {
                    "count": {
                      "minimum": 0,
                      "type": "integer"
                    },
                    "distinct_count": {
                      "minimum": 0,
                      "type": "integer"
                    },
                    "max": {
                      "type": [
                        "string",
                        "integer",
                        "number",
                        "boolean",
                        "null"
                      ]
                    },
                    "min": {
                      "type": [
                        "string",
                        "integer",
                        "number",
                        "boolean",
                        "null"
                      ]
                    },
                    "null_count": {
                      "minimum": 0,
                      "type": "integer"
                    }
                  },
                  "required": [
                    "count",
                    "distinct_count",
                    "null_count",
                    "min",
                    "max"
                  ],
                  "type": "object"
                },
                "properties": {},
                "required": [],
                "type": "object"
              }
            },
            "required": [
              "dataset_id",
              "handle_memory_id",
              "stats"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_dataset_stats"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Inspect background drain progress.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "drain_status",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "type": "object"
      },
      "intents": [
        "drain status",
        "background progress"
      ],
      "name": "moot_drain_status",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "drains": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "detail": {
                      "type": "string"
                    },
                    "name": {
                      "type": "string"
                    },
                    "pending": {
                      "minimum": 0,
                      "type": "integer"
                    },
                    "rejected": {
                      "minimum": 0,
                      "type": "integer"
                    },
                    "state": {
                      "enum": [
                        "draining",
                        "idle"
                      ],
                      "type": "string"
                    }
                  },
                  "required": [
                    "name",
                    "state",
                    "pending"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "drains"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_drain_status"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Run one on-demand maintenance and dreaming cycle.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "dream",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "associates": {
            "default": "recent",
            "description": "Association sweep mode. \"recent\" probes the 50 most-recently-filed items (default, fast, mirrors the standing-signal cadence). \"all\" runs a full-estate pass (high coverage, slower). \"off\" skips the step entirely.",
            "enum": [
              "off",
              "all",
              "recent"
            ],
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "now": {
            "type": "string"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [
        "Run one on-demand maintenance and dreaming cycle."
      ],
      "lens_lane_order": 9,
      "name": "moot_dream",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "associationsNonUniqueProbes": {
                "minimum": 0,
                "type": "integer"
              },
              "associationsWritten": {
                "minimum": 0,
                "type": "integer"
              },
              "belowThreshold": {
                "minimum": 0,
                "type": "integer"
              },
              "candidatesConsidered": {
                "minimum": 0,
                "type": "integer"
              },
              "contradictionCandidatesBorderline": {
                "minimum": 0,
                "type": "integer"
              },
              "contradictionsProposed": {
                "minimum": 0,
                "type": "integer"
              },
              "dreamedTunnelPairs": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "sourceDrawerId": {
                      "type": "string"
                    },
                    "targetDrawerId": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "sourceDrawerId",
                    "targetDrawerId"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "proposalsEmitted": {
                "items": {
                  "type": "string"
                },
                "type": "array"
              },
              "subjectsBackfilled": {
                "minimum": 0,
                "type": "integer"
              },
              "suppressedDuplicates": {
                "minimum": 0,
                "type": "integer"
              }
            },
            "required": [
              "candidatesConsidered",
              "proposalsEmitted",
              "dreamedTunnelPairs",
              "suppressedDuplicates",
              "belowThreshold",
              "contradictionsProposed",
              "contradictionCandidatesBorderline"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_dream"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Permanently erase one memory after explicit confirmation.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "erase_memory",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "confirmation": {
            "const": true,
            "type": "boolean"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "memory_id": {
            "format": "uuid",
            "type": "string"
          },
          "reason": {
            "type": "string"
          }
        },
        "required": [
          "memory_id",
          "confirmation"
        ],
        "type": "object"
      },
      "intents": [
        "permanently erase one memory after explicit confirmation"
      ],
      "name": "moot_erase_memory",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "outcome": {
                "enum": [
                  "tombstoned",
                  "tombstoned_partially",
                  "nothing_tombstoned"
                ],
                "type": "string"
              },
              "refused_sibling_memory_ids": {
                "items": {
                  "format": "uuid",
                  "type": "string"
                },
                "type": "array"
              }
            },
            "required": [
              "outcome",
              "refused_sibling_memory_ids"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_erase_memory"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Inspect the selected estate structural map.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "estate_map",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "type": "object"
      },
      "intents": [
        "estate map",
        "map estate"
      ],
      "name": "moot_estate_map",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "estate_id": {
                "format": "uuid",
                "type": "string"
              },
              "wings": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "name": {
                      "type": "string"
                    },
                    "rooms": {
                      "items": {
                        "additionalProperties": false,
                        "properties": {
                          "memory_count": {
                            "minimum": 0,
                            "type": "integer"
                          },
                          "name": {
                            "type": "string"
                          }
                        },
                        "required": [
                          "memory_count",
                          "name"
                        ],
                        "type": "object"
                      },
                      "type": "array"
                    }
                  },
                  "required": [
                    "name",
                    "rooms"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "estate_id",
              "wings"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_estate_map"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Check whether the selected estate is reachable.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "estate_ping",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "type": "object"
      },
      "intents": [
        "estate ping",
        "check estate"
      ],
      "name": "moot_estate_ping",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "build_serial": {
                "type": "string"
              },
              "estate_id": {
                "format": "uuid",
                "type": "string"
              },
              "estate_name": {
                "type": "string"
              },
              "lsa_retraining_degraded": {
                "type": "string"
              },
              "state": {
                "const": "mounted"
              },
              "update_available": {
                "type": "string"
              },
              "version_skew": {
                "type": "string"
              }
            },
            "required": [
              "build_serial",
              "estate_id",
              "estate_name",
              "state"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_estate_ping"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Inspect the selected estate status and effective surface metadata.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "estate_status",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "type": "object"
      },
      "intents": [
        "estate status",
        "inspect estate"
      ],
      "name": "moot_estate_status",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "drains": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "detail": {
                      "type": "string"
                    },
                    "name": {
                      "type": "string"
                    },
                    "pending": {
                      "minimum": 0,
                      "type": "integer"
                    },
                    "rejected": {
                      "minimum": 0,
                      "type": "integer"
                    },
                    "state": {
                      "enum": [
                        "draining",
                        "idle"
                      ],
                      "type": "string"
                    }
                  },
                  "required": [
                    "name",
                    "state",
                    "pending"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "encoders": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "fallback_reason": {
                      "type": "string"
                    },
                    "kind": {
                      "enum": [
                        "span",
                        "cross"
                      ],
                      "type": "string"
                    },
                    "lane": {
                      "enum": [
                        "recall",
                        "bulk"
                      ],
                      "type": "string"
                    },
                    "model_id": {
                      "type": "string"
                    },
                    "requested_unit": {
                      "enum": [
                        "neural-engine",
                        "gpu",
                        "cpu"
                      ],
                      "type": "string"
                    },
                    "unit": {
                      "enum": [
                        "neural-engine",
                        "gpu",
                        "cpu",
                        "not-loaded"
                      ],
                      "type": "string"
                    }
                  },
                  "required": [
                    "kind",
                    "lane",
                    "model_id",
                    "requested_unit",
                    "unit"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "estate_id": {
                "format": "uuid",
                "type": "string"
              },
              "estate_name": {
                "type": "string"
              },
              "fact_confidence_floor": {
                "maximum": 1,
                "minimum": 0,
                "type": "number"
              },
              "fact_count": {
                "minimum": 0,
                "type": "integer"
              },
              "fact_models": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "fallback_reason": {
                      "type": "string"
                    },
                    "model": {
                      "type": "string"
                    },
                    "requested_unit": {
                      "enum": [
                        "neural-engine",
                        "gpu",
                        "cpu"
                      ],
                      "type": "string"
                    },
                    "unit": {
                      "enum": [
                        "neural-engine",
                        "gpu",
                        "cpu"
                      ],
                      "type": "string"
                    }
                  },
                  "required": [
                    "model",
                    "requested_unit",
                    "unit"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "fdc_recalculation": {
                "enum": [
                  "current",
                  "missing",
                  "stale"
                ],
                "type": "string"
              },
              "memory_count": {
                "minimum": 0,
                "type": "integer"
              },
              "recall_trace_count": {
                "minimum": 0,
                "type": "integer"
              },
              "shared_content_migration": {
                "additionalProperties": false,
                "properties": {
                  "estimated_reclaimable_bytes": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "reclaimed_bytes": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "state": {
                    "type": "string"
                  }
                },
                "required": [
                  "state"
                ],
                "type": "object"
              },
              "signals": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "availability": {
                      "enum": [
                        "available",
                        "missing",
                        "dirty",
                        "unsupported",
                        "blocked"
                      ],
                      "type": "string"
                    },
                    "kind": {
                      "enum": [
                        "dense",
                        "centroid",
                        "topic",
                        "lexicon"
                      ],
                      "type": "string"
                    },
                    "model": {
                      "type": "string"
                    },
                    "reason": {
                      "type": "string"
                    },
                    "resolvedModelID": {
                      "type": "string"
                    },
                    "resultKind": {
                      "enum": [
                        "sources",
                        "containers",
                        "terms"
                      ],
                      "type": "string"
                    },
                    "supportedScopes": {
                      "items": {
                        "type": "string"
                      },
                      "type": "array"
                    }
                  },
                  "required": [
                    "availability",
                    "kind",
                    "model",
                    "resolvedModelID",
                    "resultKind",
                    "supportedScopes"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "subjects_bearing": {
                "minimum": 0,
                "type": "integer"
              },
              "subjects_eligible": {
                "minimum": 0,
                "type": "integer"
              },
              "sync_state": {
                "type": "string"
              },
              "update_available": {
                "type": "string"
              },
              "version_skew": {
                "type": "string"
              }
            },
            "required": [
              "drains",
              "encoders",
              "estate_id",
              "estate_name",
              "fact_confidence_floor",
              "fact_count",
              "fact_models",
              "fdc_recalculation",
              "memory_count",
              "signals",
              "subjects_bearing",
              "subjects_eligible",
              "sync_state"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_estate_status"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Set one fact kind's quality level: a Jev confidence level, 95 (fewest, most accurate facts) to 75 (more facts, less accurate). The installed finder package turns the level into that kind's accept rule; a level it has no rule for falls back to the next looser level, then to the kind's bins cut. Saves the level for the next fact extractor build (the server's next start, or fact extraction turned on) and reports it read back. A frozen server refuses it.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "fact_quality_level_set",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "kind": {
            "enum": [
              "age",
              "assignment",
              "assistant_info",
              "attribute",
              "birthday",
              "characteristic",
              "commitment",
              "configuration",
              "confirmation",
              "contact",
              "correction",
              "decision",
              "education",
              "event",
              "health",
              "identifier",
              "issue",
              "item_state",
              "marital_status",
              "metric",
              "name_link",
              "occupation",
              "origin",
              "physical",
              "possession",
              "preference",
              "procedure",
              "project_status",
              "purchase",
              "rationale",
              "relationship",
              "residence",
              "routine",
              "rule_policy",
              "schedule",
              "terms",
              "tool_behavior",
              "work_event",
              "work_location"
            ],
            "type": "string"
          },
          "level": {
            "enum": [
              "95",
              "90",
              "85",
              "80",
              "75"
            ],
            "type": "string"
          }
        },
        "required": [
          "kind",
          "level"
        ],
        "type": "object"
      },
      "intents": [
        "set fact quality level",
        "fact accuracy for a kind"
      ],
      "name": "moot_fact_quality_level_set",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "level": {
                "enum": [
                  "95",
                  "90",
                  "85",
                  "80",
                  "75"
                ],
                "type": "string"
              },
              "origin": {
                "enum": [
                  "setting",
                  "default",
                  "refused"
                ],
                "type": "string"
              }
            },
            "required": [
              "origin"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_fact_quality_level_set"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Show every fact kind's quality level (a Jev confidence level from 95 to 75; unset means 90) and where it came from.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "fact_quality_level_status",
      "input_schema": {
        "additionalProperties": false,
        "properties": {},
        "type": "object"
      },
      "intents": [
        "show fact quality levels",
        "fact quality level status"
      ],
      "name": "moot_fact_quality_level_status",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "levels": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "kind": {
                      "enum": [
                        "age",
                        "assignment",
                        "assistant_info",
                        "attribute",
                        "birthday",
                        "characteristic",
                        "commitment",
                        "configuration",
                        "confirmation",
                        "contact",
                        "correction",
                        "decision",
                        "education",
                        "event",
                        "health",
                        "identifier",
                        "issue",
                        "item_state",
                        "marital_status",
                        "metric",
                        "name_link",
                        "occupation",
                        "origin",
                        "physical",
                        "possession",
                        "preference",
                        "procedure",
                        "project_status",
                        "purchase",
                        "rationale",
                        "relationship",
                        "residence",
                        "routine",
                        "rule_policy",
                        "schedule",
                        "terms",
                        "tool_behavior",
                        "work_event",
                        "work_location"
                      ],
                      "type": "string"
                    },
                    "level": {
                      "enum": [
                        "95",
                        "90",
                        "85",
                        "80",
                        "75"
                      ],
                      "type": "string"
                    },
                    "origin": {
                      "enum": [
                        "setting",
                        "default",
                        "refused"
                      ],
                      "type": "string"
                    }
                  },
                  "required": [
                    "kind",
                    "level",
                    "origin"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "levels"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_fact_quality_level_status"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Search authorized facts by text or typed fact fields.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "fact_search",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "assertion_kinds": {
            "items": {
              "type": "string"
            },
            "type": "array"
          },
          "catalog_id": {
            "type": "string"
          },
          "cursor": {
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "filter": {
            "enum": [
              "provisional",
              "accepted"
            ],
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "modalities": {
            "items": {
              "type": "string"
            },
            "type": "array"
          },
          "object": {
            "type": "string"
          },
          "polarities": {
            "items": {
              "type": "string"
            },
            "type": "array"
          },
          "predicate": {
            "type": "string"
          },
          "predicates": {
            "items": {
              "type": "string"
            },
            "type": "array"
          },
          "query": {
            "type": "string"
          },
          "shape_id": {
            "type": "string"
          },
          "source_ids": {
            "items": {
              "type": "string"
            },
            "type": "array"
          },
          "source_states": {
            "items": {
              "type": "string"
            },
            "type": "array"
          },
          "subject": {
            "type": "string"
          }
        },
        "type": "object"
      },
      "intents": [
        "Search authorized facts by text or typed fact fields."
      ],
      "name": "moot_fact_search",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "coverage": {
                "type": "object"
              },
              "enumerationComplete": {
                "type": "boolean"
              },
              "facts": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "canonicalValue": {
                      "type": "object"
                    },
                    "canonical_value": {
                      "type": "object"
                    },
                    "event_time": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "evidence": {
                      "type": "object"
                    },
                    "evidence_quote": {
                      "type": "string"
                    },
                    "fact_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "object": {
                      "type": "string"
                    },
                    "predicate": {
                      "type": "string"
                    },
                    "provisional": {
                      "type": "boolean"
                    },
                    "sourceContext": {
                      "type": "object"
                    },
                    "source_event_time": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "source_filed_at": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "source_memory_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "source_state": {
                      "type": "string"
                    },
                    "source_superseded_by": {
                      "items": {
                        "format": "uuid",
                        "type": "string"
                      },
                      "type": "array"
                    },
                    "state": {
                      "type": "string"
                    },
                    "subject": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "fact_id",
                    "subject",
                    "predicate",
                    "object",
                    "provisional"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "nextCursor": {
                "type": [
                  "string",
                  "null"
                ]
              },
              "snapshotRevision": {
                "type": "string"
              }
            },
            "required": [
              "facts"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_fact_search"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Read the ordered fact history for a subject.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "fact_timeline",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "assertion_kinds": {
            "items": {
              "type": "string"
            },
            "type": "array"
          },
          "catalog_id": {
            "type": "string"
          },
          "cursor": {
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "modalities": {
            "items": {
              "type": "string"
            },
            "type": "array"
          },
          "polarities": {
            "items": {
              "type": "string"
            },
            "type": "array"
          },
          "predicate": {
            "type": "string"
          },
          "predicates": {
            "items": {
              "type": "string"
            },
            "type": "array"
          },
          "shape_id": {
            "type": "string"
          },
          "source_ids": {
            "items": {
              "type": "string"
            },
            "type": "array"
          },
          "source_states": {
            "items": {
              "type": "string"
            },
            "type": "array"
          },
          "subject": {
            "type": "string"
          }
        },
        "required": [
          "subject"
        ],
        "type": "object"
      },
      "intents": [
        "Read the ordered fact history for a subject."
      ],
      "name": "moot_fact_timeline",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "coverage": {
                "type": "object"
              },
              "enumerationComplete": {
                "type": "boolean"
              },
              "facts": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "canonicalValue": {
                      "type": "object"
                    },
                    "canonical_value": {
                      "type": "object"
                    },
                    "event_time": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "evidence": {
                      "type": "object"
                    },
                    "evidence_quote": {
                      "type": "string"
                    },
                    "fact_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "object": {
                      "type": "string"
                    },
                    "predicate": {
                      "type": "string"
                    },
                    "provisional": {
                      "type": "boolean"
                    },
                    "sourceContext": {
                      "type": "object"
                    },
                    "source_event_time": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "source_filed_at": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "source_memory_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "source_state": {
                      "type": "string"
                    },
                    "source_superseded_by": {
                      "items": {
                        "format": "uuid",
                        "type": "string"
                      },
                      "type": "array"
                    },
                    "state": {
                      "type": "string"
                    },
                    "subject": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "fact_id",
                    "subject",
                    "predicate",
                    "object",
                    "provisional"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "nextCursor": {
                "type": [
                  "string",
                  "null"
                ]
              },
              "snapshotRevision": {
                "type": "string"
              }
            },
            "required": [
              "facts"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_fact_timeline"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Search authorized peer estates from the requesting estate.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "federated_recall",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "filter": {
            "type": "string"
          },
          "hydration_level": {
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "ordering": {
            "type": "string"
          },
          "requester_estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [
        "Search authorized peer estates from the requesting estate."
      ],
      "name": "moot_federated_recall",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "grant_id": {
                "format": "uuid",
                "type": "string"
              },
              "requester_estate_id": {
                "format": "uuid",
                "type": "string"
              },
              "results": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "context": {
                      "type": "string"
                    },
                    "event_time": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "excerpt": {
                      "maxLength": 512,
                      "type": "string"
                    },
                    "fetch": {
                      "additionalProperties": false,
                      "properties": {
                        "arguments": {
                          "additionalProperties": false,
                          "properties": {
                            "memory_id": {
                              "format": "uuid",
                              "type": "string"
                            }
                          },
                          "required": [
                            "memory_id"
                          ],
                          "type": "object"
                        },
                        "tool": {
                          "const": "moot_memory_get"
                        }
                      },
                      "required": [
                        "tool",
                        "arguments"
                      ],
                      "type": "object"
                    },
                    "memory_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "provenance": {
                      "type": "string"
                    },
                    "score": {
                      "type": "number"
                    },
                    "subject": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "memory_id",
                    "event_time",
                    "fetch"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "source_estate_id": {
                "format": "uuid",
                "type": "string"
              }
            },
            "required": [
              "source_estate_id",
              "requester_estate_id",
              "grant_id",
              "results"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_federated_recall"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "File a structured dataset into the selected estate.",
      "destructive": false,
      "effect": "write",
      "example": null,
      "identity": "file_dataset",
      "input_schema": {
        "additionalProperties": false,
        "oneOf": [
          {
            "not": {
              "required": [
                "csv_path"
              ]
            },
            "required": [
              "rows"
            ]
          },
          {
            "not": {
              "required": [
                "rows"
              ]
            },
            "required": [
              "csv_path"
            ]
          }
        ],
        "properties": {
          "columns": {
            "type": "array"
          },
          "csv_path": {
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "location": {
            "type": "string"
          },
          "name": {
            "type": "string"
          },
          "rows": {
            "type": "array"
          },
          "sensitivity": {
            "enum": [
              "normal",
              "elevated",
              "restricted",
              "secret"
            ],
            "type": "string"
          },
          "wing": {
            "type": "string"
          }
        },
        "required": [
          "name",
          "location"
        ],
        "type": "object"
      },
      "intents": [
        "File a structured dataset into the selected estate."
      ],
      "name": "moot_file_dataset",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "columns": {
                "minimum": 0,
                "type": "integer"
              },
              "dataset_id": {
                "format": "uuid",
                "type": "string"
              },
              "handle_memory_id": {
                "format": "uuid",
                "type": "string"
              },
              "rows": {
                "minimum": 0,
                "type": "integer"
              },
              "sensitivity": {
                "enum": [
                  "normal",
                  "elevated",
                  "restricted",
                  "secret"
                ],
                "type": "string"
              },
              "signatures": {
                "type": "string"
              }
            },
            "required": [
              "dataset_id",
              "handle_memory_id",
              "columns",
              "rows",
              "signatures"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_file_dataset"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Store a typed fact, optionally grounded in a source memory.",
      "destructive": false,
      "effect": "write",
      "example": null,
      "identity": "file_fact",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "event_time": {
            "format": "date-time",
            "type": "string"
          },
          "object": {
            "type": "string"
          },
          "predicate": {
            "type": "string"
          },
          "source_memory_id": {
            "format": "uuid",
            "type": "string"
          },
          "subject": {
            "type": "string"
          }
        },
        "required": [
          "subject",
          "predicate",
          "object"
        ],
        "type": "object"
      },
      "intents": [
        "Store a typed fact, optionally grounded in a source memory."
      ],
      "name": "moot_file_fact",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "event_time": {
                "format": "date-time",
                "type": "string"
              },
              "fact_id": {
                "format": "uuid",
                "type": "string"
              },
              "state": {
                "type": "string"
              }
            },
            "required": [
              "fact_id",
              "state"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_file_fact"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "File a durable memory with explicit subject and placement.",
      "destructive": false,
      "effect": "write",
      "example": null,
      "identity": "file_memory",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "content": {
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "event_time": {
            "format": "date-time",
            "type": "string"
          },
          "exportability": {
            "enum": [
              "private",
              "public"
            ],
            "type": "string"
          },
          "impatient": {
            "type": "boolean"
          },
          "kind": {
            "enum": [
              "prose",
              "code",
              "transcript",
              "list",
              "structured_json",
              "image_caption"
            ],
            "type": "string"
          },
          "location": {
            "type": "string"
          },
          "sensitivity": {
            "enum": [
              "normal",
              "elevated",
              "restricted",
              "secret"
            ],
            "type": "string"
          },
          "subject": {
            "type": "string"
          },
          "wing": {
            "type": "string"
          }
        },
        "required": [
          "content",
          "subject",
          "location"
        ],
        "type": "object"
      },
      "intents": [
        "file memory",
        "remember"
      ],
      "name": "moot_file_memory",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "event_time": {
                "format": "date-time",
                "type": "string"
              },
              "memory_id": {
                "format": "uuid",
                "type": "string"
              },
              "placement": {
                "additionalProperties": false,
                "properties": {
                  "wing": {
                    "type": "string"
                  }
                },
                "required": [
                  "wing"
                ],
                "type": "object"
              },
              "sensitivity": {
                "enum": [
                  "normal",
                  "elevated",
                  "restricted",
                  "secret"
                ],
                "type": "string"
              }
            },
            "required": [
              "memory_id"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_file_memory"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Discover the callable operations in this incomplete ARIA v2 build or inspect one exact operation.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "help",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "intent": {
            "type": "string"
          },
          "tool": {
            "type": "string"
          }
        },
        "type": "object"
      },
      "intents": [
        "help",
        "discover tools"
      ],
      "name": "moot_help",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "oneOf": [
              {
                "additionalProperties": false,
                "properties": {
                  "operation": {
                    "additionalProperties": false,
                    "properties": {
                      "description": {
                        "type": "string"
                      },
                      "effect": {
                        "enum": [
                          "read",
                          "write"
                        ],
                        "type": "string"
                      },
                      "id": {
                        "type": "string"
                      },
                      "input_schema": {
                        "type": "object"
                      },
                      "intents": {
                        "items": {
                          "type": "string"
                        },
                        "type": "array"
                      },
                      "name": {
                        "type": "string"
                      },
                      "output_schema": {
                        "type": "object"
                      }
                    },
                    "required": [
                      "id",
                      "name",
                      "description",
                      "effect",
                      "input_schema",
                      "output_schema",
                      "intents"
                    ],
                    "type": "object"
                  }
                },
                "required": [
                  "operation"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "intent": {
                    "type": "string"
                  },
                  "operations": {
                    "items": {
                      "additionalProperties": false,
                      "properties": {
                        "description": {
                          "type": "string"
                        },
                        "effect": {
                          "enum": [
                            "read",
                            "write"
                          ],
                          "type": "string"
                        },
                        "id": {
                          "type": "string"
                        },
                        "input_schema": {
                          "type": "object"
                        },
                        "intents": {
                          "items": {
                            "type": "string"
                          },
                          "type": "array"
                        },
                        "name": {
                          "type": "string"
                        },
                        "output_schema": {
                          "type": "object"
                        }
                      },
                      "required": [
                        "id",
                        "name",
                        "description",
                        "effect",
                        "input_schema",
                        "output_schema",
                        "intents"
                      ],
                      "type": "object"
                    },
                    "type": "array"
                  }
                },
                "required": [
                  "intent",
                  "operations"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "directory_records": {
                    "items": {
                      "additionalProperties": false,
                      "properties": {
                        "callable": {
                          "const": false
                        },
                        "callable_tools": {
                          "items": {
                            "type": "string"
                          },
                          "type": "array"
                        },
                        "description": {
                          "type": "string"
                        },
                        "recipe_id": {
                          "type": "string"
                        }
                      },
                      "required": [
                        "recipe_id",
                        "description",
                        "callable",
                        "callable_tools"
                      ],
                      "type": "object"
                    },
                    "type": "array"
                  },
                  "operations": {
                    "items": {
                      "additionalProperties": false,
                      "properties": {
                        "description": {
                          "type": "string"
                        },
                        "effect": {
                          "enum": [
                            "read",
                            "write"
                          ],
                          "type": "string"
                        },
                        "id": {
                          "type": "string"
                        },
                        "input_schema": {
                          "type": "object"
                        },
                        "intents": {
                          "items": {
                            "type": "string"
                          },
                          "type": "array"
                        },
                        "name": {
                          "type": "string"
                        },
                        "output_schema": {
                          "type": "object"
                        }
                      },
                      "required": [
                        "id",
                        "name",
                        "description",
                        "effect",
                        "input_schema",
                        "output_schema",
                        "intents"
                      ],
                      "type": "object"
                    },
                    "type": "array"
                  }
                },
                "required": [
                  "operations",
                  "directory_records"
                ],
                "type": "object"
              }
            ]
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_help"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Analyze authorized memories for contradiction candidates without filing links.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "hunt_contradictions",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "maximum": 1000,
            "minimum": 1,
            "type": "integer"
          }
        },
        "type": "object"
      },
      "intents": [
        "Analyze authorized memories for contradiction candidates without filing links."
      ],
      "lens_lane_order": 12,
      "name": "moot_hunt_contradictions",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "analysis_ref": {
                "minLength": 1,
                "type": "string"
              },
              "candidates": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "candidate_id": {
                      "minLength": 1,
                      "type": "string"
                    },
                    "reason": {
                      "minLength": 1,
                      "type": "string"
                    },
                    "source": {
                      "additionalProperties": false,
                      "properties": {
                        "event_time": {
                          "format": "date-time",
                          "type": "string"
                        },
                        "excerpt": {
                          "type": "string"
                        },
                        "fetch": {
                          "additionalProperties": false,
                          "properties": {
                            "arguments": {
                              "additionalProperties": false,
                              "properties": {
                                "memory_id": {
                                  "format": "uuid",
                                  "type": "string"
                                }
                              },
                              "required": [
                                "memory_id"
                              ],
                              "type": "object"
                            },
                            "tool": {
                              "const": "moot_memory_get"
                            }
                          },
                          "required": [
                            "tool",
                            "arguments"
                          ],
                          "type": "object"
                        },
                        "memory_id": {
                          "format": "uuid",
                          "type": "string"
                        }
                      },
                      "required": [
                        "memory_id",
                        "excerpt",
                        "event_time",
                        "fetch"
                      ],
                      "type": "object"
                    },
                    "target": {
                      "additionalProperties": false,
                      "properties": {
                        "event_time": {
                          "format": "date-time",
                          "type": "string"
                        },
                        "excerpt": {
                          "type": "string"
                        },
                        "fetch": {
                          "additionalProperties": false,
                          "properties": {
                            "arguments": {
                              "additionalProperties": false,
                              "properties": {
                                "memory_id": {
                                  "format": "uuid",
                                  "type": "string"
                                }
                              },
                              "required": [
                                "memory_id"
                              ],
                              "type": "object"
                            },
                            "tool": {
                              "const": "moot_memory_get"
                            }
                          },
                          "required": [
                            "tool",
                            "arguments"
                          ],
                          "type": "object"
                        },
                        "memory_id": {
                          "format": "uuid",
                          "type": "string"
                        }
                      },
                      "required": [
                        "memory_id",
                        "excerpt",
                        "event_time",
                        "fetch"
                      ],
                      "type": "object"
                    }
                  },
                  "required": [
                    "candidate_id",
                    "reason",
                    "source",
                    "target"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "expires_at": {
                "format": "date-time",
                "type": "string"
              }
            },
            "required": [
              "analysis_ref",
              "expires_at",
              "candidates"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_hunt_contradictions"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Turn the optional cloud fact judge (TypeSafe's Jev) off, clear its TypeSafe API key, or both. Turning it on and setting the key are CLI-only (mootx01 jev-judge), so no key passes through an AI client. When a key is set and the judge is on, each extracted fact's span text, the fact and its template's meaning are sent to Jev, except from a private, secret, non-exportable or vault-imported source; any failure leaves the fact to the on-device judge. Off by default. Reports the setting read back, never the key. A frozen server refuses it.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "jev_judge_set",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "clear_key": {
            "type": "boolean"
          },
          "judge": {
            "enum": [
              "off"
            ],
            "type": "string"
          }
        },
        "type": "object"
      },
      "intents": [
        "turn off jev judge",
        "clear jev judge key"
      ],
      "name": "moot_jev_judge_set",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "judge": {
                "enum": [
                  "on",
                  "off"
                ],
                "type": "string"
              },
              "key_set": {
                "type": "boolean"
              },
              "origin": {
                "enum": [
                  "setting",
                  "default",
                  "refused"
                ],
                "type": "string"
              }
            },
            "required": [
              "origin"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_jev_judge_set"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Show whether the optional cloud fact judge (TypeSafe's Jev) is on and whether its API key is set; never shows the key.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "jev_judge_status",
      "input_schema": {
        "additionalProperties": false,
        "properties": {},
        "type": "object"
      },
      "intents": [
        "show jev judge",
        "jev judge status"
      ],
      "name": "moot_jev_judge_status",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "judge": {
                "enum": [
                  "on",
                  "off"
                ],
                "type": "string"
              },
              "key_set": {
                "type": "boolean"
              },
              "origin": {
                "enum": [
                  "setting",
                  "default",
                  "refused"
                ],
                "type": "string"
              }
            },
            "required": [
              "judge",
              "origin",
              "key_set"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_jev_judge_status"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Import a local JSON source into the selected estate.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "json_import",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "path": {
            "type": "string"
          },
          "return_id_map": {
            "type": "boolean"
          },
          "topics": {
            "enum": [
              "cycle",
              "now"
            ],
            "type": "string"
          }
        },
        "required": [
          "path"
        ],
        "type": "object"
      },
      "intents": [
        "Import a local JSON source into the selected estate."
      ],
      "name": "moot_json_import",
      "open_world": true,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "drawers_written": {
                "minimum": 0,
                "type": "integer"
              },
              "enqueued_for_encode": {
                "minimum": 0,
                "type": "integer"
              },
              "facts_written": {
                "minimum": 0,
                "type": "integer"
              },
              "id_map": {
                "additionalProperties": {
                  "format": "uuid",
                  "type": "string"
                },
                "type": "object"
              },
              "maintenance": {
                "additionalProperties": false,
                "properties": {
                  "completed": {
                    "type": "boolean"
                  },
                  "failure": {
                    "type": "string"
                  },
                  "lanes": {
                    "enum": [
                      "all",
                      "dense"
                    ],
                    "type": "string"
                  },
                  "lexicon_wing_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "lexicon_wings": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "lsa_lane": {
                    "enum": [
                      "disabled"
                    ],
                    "type": "string"
                  },
                  "owed_signal_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "owed_signals": {
                    "items": {
                      "additionalProperties": false,
                      "properties": {
                        "lane": {
                          "enum": [
                            "lsa",
                            "lexicon",
                            "topics"
                          ],
                          "type": "string"
                        },
                        "reason": {
                          "type": "string"
                        },
                        "scope_id": {
                          "type": "string"
                        }
                      },
                      "required": [
                        "lane",
                        "reason",
                        "scope_id"
                      ],
                      "type": "object"
                    },
                    "type": "array"
                  },
                  "owed_topic_room_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "owed_topic_rooms": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "rebuilt_wing_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "rebuilt_wings": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "scope": {
                    "enum": [
                      "estate",
                      "wing",
                      "import"
                    ],
                    "type": "string"
                  },
                  "topic_room_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "topic_rooms": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "topics": {
                    "enum": [
                      "cycle",
                      "now"
                    ],
                    "type": "string"
                  },
                  "touched_wing_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "touched_wings": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  }
                },
                "required": [
                  "completed",
                  "lanes",
                  "lexicon_wing_count",
                  "lexicon_wings",
                  "owed_topic_room_count",
                  "owed_topic_rooms",
                  "rebuilt_wing_count",
                  "rebuilt_wings",
                  "scope",
                  "topic_room_count",
                  "topic_rooms",
                  "touched_wing_count",
                  "touched_wings"
                ],
                "type": "object"
              },
              "seed_name": {
                "type": "string"
              },
              "seed_sha256": {
                "pattern": "^[0-9a-f]{64}$",
                "type": "string"
              },
              "subjects_debt": {
                "minimum": 0,
                "type": "integer"
              },
              "subjects_provided": {
                "minimum": 0,
                "type": "integer"
              },
              "tunnels_created": {
                "minimum": 0,
                "type": "integer"
              }
            },
            "required": [
              "seed_name",
              "drawers_written",
              "facts_written",
              "tunnels_created",
              "enqueued_for_encode",
              "subjects_provided",
              "subjects_debt",
              "seed_sha256"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_json_import"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": [
        "vault"
      ]
    },
    {
      "description": "Predict next-likely actions from historical patterns.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_anticipate",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "targetKind": {
            "type": "string"
          }
        },
        "required": [
          "targetKind"
        ],
        "type": "object"
      },
      "intents": [
        "Predict next-likely actions from historical patterns."
      ],
      "lens_lane_order": 26,
      "name": "moot_lens_anticipate",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "actions": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "action": {
                      "type": "integer"
                    },
                    "count": {
                      "type": "integer"
                    },
                    "successRate": {
                      "type": "number"
                    }
                  },
                  "required": [
                    "action",
                    "successRate",
                    "count"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "actions"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_anticipate"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Mine multi-antecedent association rules from the audit log.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_apriori",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [
        "Mine multi-antecedent association rules from the audit log."
      ],
      "lens_lane_order": 36,
      "name": "moot_lens_apriori",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "rules": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "antecedent": {
                      "items": {
                        "type": "string"
                      },
                      "type": "array"
                    },
                    "confidence": {
                      "type": "number"
                    },
                    "consequent": {
                      "type": "string"
                    },
                    "evidenceCount": {
                      "type": "integer"
                    },
                    "lift": {
                      "type": "number"
                    },
                    "support": {
                      "type": "number"
                    }
                  },
                  "required": [
                    "antecedent",
                    "consequent",
                    "support",
                    "confidence",
                    "lift",
                    "evidenceCount"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "rules"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_apriori"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Mine association rules from memory facets or a dataset.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_associations",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "dataset_id": {
            "format": "uuid",
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [
        "Mine association rules from memory facets or a dataset."
      ],
      "lens_lane_order": 34,
      "name": "moot_lens_associations",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "drawerCount": {
                "type": "integer"
              },
              "labelOverflow": {
                "type": "boolean"
              },
              "rowCount": {
                "type": "integer"
              },
              "rules": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "antecedent": {
                      "type": "string"
                    },
                    "confidence": {
                      "type": "number"
                    },
                    "consequent": {
                      "type": "string"
                    },
                    "conviction": {
                      "type": "number"
                    },
                    "exemplarDrawerIDs": {
                      "items": {
                        "type": "string"
                      },
                      "type": "array"
                    },
                    "leverage": {
                      "type": "number"
                    },
                    "lift": {
                      "type": "number"
                    },
                    "support": {
                      "type": "number"
                    }
                  },
                  "required": [
                    "antecedent",
                    "consequent",
                    "support",
                    "confidence",
                    "lift",
                    "conviction",
                    "leverage",
                    "exemplarDrawerIDs"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "rules",
              "labelOverflow"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_associations"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Compare representation against a reference distribution.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_bias",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "reference": {
            "type": "array"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [
        "Compare representation against a reference distribution."
      ],
      "lens_lane_order": 19,
      "name": "moot_lens_bias",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "biasedAgainst": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "bias": {
                      "type": "number"
                    },
                    "label": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "label",
                    "bias"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "biasedFor": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "bias": {
                      "type": "number"
                    },
                    "label": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "label",
                    "bias"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "dismissal": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "nodeId": {
                      "type": "string"
                    },
                    "rate": {
                      "type": "number"
                    }
                  },
                  "required": [
                    "nodeId",
                    "rate"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "learned": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "dismissals": {
                      "type": "integer"
                    },
                    "endorsements": {
                      "type": "integer"
                    },
                    "label": {
                      "type": "string"
                    },
                    "strength": {
                      "type": "number"
                    }
                  },
                  "required": [
                    "label",
                    "strength",
                    "endorsements",
                    "dismissals"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "biasedFor",
              "biasedAgainst",
              "dismissal",
              "learned"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_bias"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Find low-cohesion memories or dataset anomalies.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_cohesion",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "dataset_id": {
            "format": "uuid",
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [
        "Find low-cohesion memories or dataset anomalies."
      ],
      "lens_lane_order": 22,
      "name": "moot_lens_cohesion",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "oneOf": [
              {
                "additionalProperties": false,
                "properties": {
                  "considered": {
                    "type": "integer"
                  },
                  "outliers": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  }
                },
                "required": [
                  "considered",
                  "outliers"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "rowsScored": {
                    "type": "integer"
                  },
                  "topAnomalies": {
                    "items": {
                      "additionalProperties": false,
                      "properties": {
                        "rowIndex": {
                          "type": "integer"
                        },
                        "score": {
                          "type": "number"
                        }
                      },
                      "required": [
                        "rowIndex",
                        "score"
                      ],
                      "type": "object"
                    },
                    "type": "array"
                  }
                },
                "required": [
                  "rowsScored",
                  "topAnomalies"
                ],
                "type": "object"
              }
            ]
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_cohesion"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Measure entropy and optional mutual information over a field.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_complexity",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "dataset_id": {
            "format": "uuid",
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "fieldA": {
            "type": "string"
          },
          "fieldB": {
            "type": "string"
          }
        },
        "required": [
          "fieldA"
        ],
        "type": "object"
      },
      "intents": [
        "Measure entropy and optional mutual information over a field."
      ],
      "lens_lane_order": 33,
      "name": "moot_lens_complexity",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "nonNullCount": {
                "type": "integer"
              },
              "nullCount": {
                "type": "integer"
              },
              "result": {
                "additionalProperties": false,
                "properties": {
                  "entropyA": {
                    "type": "number"
                  },
                  "entropyB": {
                    "type": "number"
                  },
                  "mutualInformation": {
                    "type": "number"
                  }
                },
                "required": [
                  "entropyA"
                ],
                "type": "object"
              },
              "totalCount": {
                "type": "integer"
              }
            },
            "required": [
              "result"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_complexity"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Mine formal concepts from recalled memories or a dataset.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_concepts",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "recall_limit": {
            "minimum": 1,
            "type": "integer"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [
        "Mine formal concepts from recalled memories or a dataset."
      ],
      "lens_lane_order": 35,
      "name": "moot_lens_concepts",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "concepts": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "extentDrawerIDs": {
                      "items": {
                        "type": "string"
                      },
                      "type": "array"
                    },
                    "intent": {
                      "items": {
                        "type": "string"
                      },
                      "type": "array"
                    },
                    "stability": {
                      "type": "number"
                    },
                    "support": {
                      "type": "integer"
                    }
                  },
                  "required": [
                    "intent",
                    "extentDrawerIDs",
                    "support"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "coverDeltas": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "addedAttributes": {
                      "items": {
                        "type": "string"
                      },
                      "type": "array"
                    },
                    "lowerIntent": {
                      "items": {
                        "type": "string"
                      },
                      "type": "array"
                    }
                  },
                  "required": [
                    "lowerIntent",
                    "addedAttributes"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "drawerCount": {
                "type": "integer"
              },
              "implications": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "conclusion": {
                      "items": {
                        "type": "string"
                      },
                      "type": "array"
                    },
                    "premise": {
                      "items": {
                        "type": "string"
                      },
                      "type": "array"
                    }
                  },
                  "required": [
                    "premise",
                    "conclusion"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "implicationsTruncated": {
                "type": "boolean"
              }
            },
            "required": [
              "concepts",
              "drawerCount",
              "coverDeltas",
              "implications",
              "implicationsTruncated"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_concepts"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Detect community structure in the memory graph.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_constellation",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "wing": {
            "type": "string"
          }
        },
        "required": [
          "wing"
        ],
        "type": "object"
      },
      "intents": [
        "Detect community structure in the memory graph."
      ],
      "lens_lane_order": 15,
      "name": "moot_lens_constellation",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "communities": {
                "items": {
                  "items": {
                    "type": "string"
                  },
                  "type": "array"
                },
                "type": "array"
              }
            },
            "required": [
              "communities"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_constellation"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Surface recorded contradictions and proposed findings.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_contradiction",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [
        "Surface recorded contradictions and proposed findings."
      ],
      "lens_lane_order": 23,
      "name": "moot_lens_contradiction",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "conflictingFacts": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "objects": {
                      "items": {
                        "type": "string"
                      },
                      "type": "array"
                    },
                    "predicate": {
                      "type": "string"
                    },
                    "subject": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "subject",
                    "predicate",
                    "objects"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "contradictsTunnels": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "id": {
                      "type": "string"
                    },
                    "lifecycle": {
                      "enum": [
                        "active",
                        "proposed"
                      ],
                      "type": "string"
                    },
                    "sourceDrawerId": {
                      "type": "string"
                    },
                    "targetDrawerId": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "id",
                    "lifecycle"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "totalConflictingFactGroupCount": {
                "minimum": 0,
                "type": "integer"
              },
              "totalContradictionCount": {
                "minimum": 0,
                "type": "integer"
              },
              "withheldConflictingFactGroupCount": {
                "minimum": 0,
                "type": "integer"
              },
              "withheldContradictionCount": {
                "minimum": 0,
                "type": "integer"
              }
            },
            "required": [
              "conflictingFacts",
              "contradictsTunnels",
              "totalConflictingFactGroupCount",
              "totalContradictionCount",
              "withheldConflictingFactGroupCount",
              "withheldContradictionCount"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_contradiction"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Measure thematic divergence from a comparison estate.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_divergence",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "comparison_estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [
          "comparison_estate_id"
        ],
        "type": "object"
      },
      "intents": [
        "Measure thematic divergence from a comparison estate."
      ],
      "lens_lane_order": 29,
      "name": "moot_lens_divergence",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "aCount": {
                "type": "integer"
              },
              "bCount": {
                "type": "integer"
              },
              "divergence": {
                "additionalProperties": false,
                "properties": {
                  "jensenShannon": {
                    "type": "number"
                  },
                  "klDivergence": {
                    "type": "number"
                  }
                },
                "required": [
                  "jensenShannon",
                  "klDivergence"
                ],
                "type": "object"
              }
            },
            "required": [
              "aCount",
              "bCount",
              "divergence"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_divergence"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Measure distribution drift across a temporal split.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_drift",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "splitAt": {
            "type": "string"
          }
        },
        "required": [
          "splitAt"
        ],
        "type": "object"
      },
      "intents": [
        "Measure distribution drift across a temporal split."
      ],
      "lens_lane_order": 20,
      "name": "moot_lens_drift",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "afterCount": {
                "type": "integer"
              },
              "beforeCount": {
                "type": "integer"
              },
              "drift": {
                "additionalProperties": false,
                "properties": {
                  "jensenShannon": {
                    "type": "number"
                  },
                  "klDivergence": {
                    "type": "number"
                  }
                },
                "required": [
                  "jensenShannon",
                  "klDivergence"
                ],
                "type": "object"
              }
            },
            "required": [
              "beforeCount",
              "afterCount",
              "drift"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_drift"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Run bounded spreading activation from one seed memory.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_free_association",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "k": {
            "type": "string"
          },
          "seed_memory_id": {
            "format": "uuid",
            "type": "string"
          },
          "walkLength": {
            "type": "string"
          },
          "wing": {
            "type": "string"
          }
        },
        "required": [
          "wing",
          "seed_memory_id"
        ],
        "type": "object"
      },
      "intents": [
        "Run bounded spreading activation from one seed memory."
      ],
      "lens_lane_order": 16,
      "name": "moot_lens_free_association",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "associations": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "activation": {
                      "type": "number"
                    },
                    "drawerID": {
                      "type": "string"
                    },
                    "eventTime": {
                      "format": "date-time",
                      "type": "string"
                    }
                  },
                  "required": [
                    "drawerID",
                    "activation"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "associations"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_free_association"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Identify hub memories by graph centrality.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_keystones",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "keystoneOnly": {
            "type": "string"
          },
          "topK": {
            "type": "string"
          },
          "wing": {
            "type": "string"
          }
        },
        "required": [
          "wing"
        ],
        "type": "object"
      },
      "intents": [
        "Identify hub memories by graph centrality."
      ],
      "lens_lane_order": 14,
      "name": "moot_lens_keystones",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "keystones": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "bestSpan": {
                      "type": "string"
                    },
                    "centrality": {
                      "type": "number"
                    },
                    "eventTime": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "id": {
                      "type": "string"
                    },
                    "subject": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "id",
                    "centrality"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "keystones"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_keystones"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Extract latent topic clusters.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_latent_themes",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [
        "Extract latent topic clusters."
      ],
      "lens_lane_order": 18,
      "name": "moot_lens_latent_themes",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "k": {
                "type": "integer"
              },
              "loadings": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "dominantTheme": {
                      "type": "integer"
                    },
                    "label": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "label",
                    "dominantTheme"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "k",
              "loadings"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_latent_themes"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Measure memory-fingerprint similarity across time windows.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_moment",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "comparison_windows": {
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "windowEnd": {
            "type": "string"
          },
          "windowStart": {
            "type": "string"
          }
        },
        "required": [
          "windowStart",
          "windowEnd"
        ],
        "type": "object"
      },
      "intents": [
        "Measure memory-fingerprint similarity across time windows."
      ],
      "lens_lane_order": 30,
      "name": "moot_lens_moment",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "ranking": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "hammingDistance": {
                      "type": "integer"
                    }
                  },
                  "required": [
                    "hammingDistance"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "windowCount": {
                "type": "integer"
              }
            },
            "required": [
              "windowCount",
              "ranking"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_moment"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Inspect one memory's movement and churn history.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_node_motion",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "memory_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [
          "memory_id"
        ],
        "type": "object"
      },
      "intents": [
        "Inspect one memory's movement and churn history."
      ],
      "lens_lane_order": 21,
      "name": "moot_lens_node_motion",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "anchorTrajectory": {
                "items": {
                  "type": "integer"
                },
                "type": "array"
              },
              "anomaly": {
                "enum": [
                  "churning",
                  "reanchored",
                  "stable"
                ],
                "type": "string"
              },
              "currentAnchor": {
                "type": "integer"
              },
              "eventCount": {
                "type": "integer"
              },
              "lastEventPhysicalMs": {
                "type": "integer"
              },
              "reanchored": {
                "type": "boolean"
              },
              "rowID": {
                "type": "string"
              },
              "volatility": {
                "type": "number"
              }
            },
            "required": [
              "rowID",
              "volatility",
              "eventCount",
              "anchorTrajectory",
              "reanchored",
              "anomaly"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_node_motion"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Measure thematic overlap with a comparison estate.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_overlap",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "comparison_estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [
          "comparison_estate_id"
        ],
        "type": "object"
      },
      "intents": [
        "Measure thematic overlap with a comparison estate."
      ],
      "lens_lane_order": 28,
      "name": "moot_lens_overlap",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "aSufficient": {
                "type": "boolean"
              },
              "bSufficient": {
                "type": "boolean"
              },
              "overlap": {
                "type": "number"
              }
            },
            "required": [
              "overlap",
              "aSufficient",
              "bSufficient"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_overlap"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Retrieve memories by partial-cue similarity to an anchor.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_partial_cue",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "anchor_memory_id": {
            "format": "uuid",
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "mode": {
            "enum": [
              "feelsLike",
              "aboutThis",
              "fromThen"
            ],
            "type": "string"
          }
        },
        "required": [
          "anchor_memory_id"
        ],
        "type": "object"
      },
      "intents": [
        "Retrieve memories by partial-cue similarity to an anchor."
      ],
      "lens_lane_order": 25,
      "name": "moot_lens_partial_cue",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "capabilities": {
                "additionalProperties": false,
                "properties": {
                  "discrimination": {
                    "enum": [
                      "low",
                      "medium"
                    ],
                    "type": "string"
                  },
                  "temporal": {
                    "additionalProperties": false,
                    "properties": {
                      "from": {
                        "type": "string"
                      },
                      "grab": {
                        "enum": [
                          "pool",
                          "dated"
                        ],
                        "type": "string"
                      },
                      "mode": {
                        "enum": [
                          "loose",
                          "tight"
                        ],
                        "type": "string"
                      },
                      "source": {
                        "type": "string"
                      },
                      "to": {
                        "type": "string"
                      },
                      "widenedDays": {
                        "type": "integer"
                      }
                    },
                    "required": [
                      "mode",
                      "source",
                      "grab",
                      "from",
                      "to"
                    ],
                    "type": "object"
                  },
                  "walk": {
                    "additionalProperties": false,
                    "properties": {
                      "stage": {
                        "enum": [
                          "stage1_session_hybrid",
                          "stage2_precise_hamming"
                        ],
                        "type": "string"
                      },
                      "stoppedEarly": {
                        "type": "boolean"
                      }
                    },
                    "required": [
                      "stage",
                      "stoppedEarly"
                    ],
                    "type": "object"
                  }
                },
                "required": [],
                "type": "object"
              },
              "results": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "bestSpan": {
                      "type": "string"
                    },
                    "distilled": {
                      "type": "string"
                    },
                    "eventTime": {
                      "type": "string"
                    },
                    "id": {
                      "type": "string"
                    },
                    "representation": {
                      "const": "distilled"
                    },
                    "retrievalSource": {
                      "enum": [
                        "anchor",
                        "walk",
                        "both",
                        "hit",
                        "fact",
                        "fact-match",
                        "tunnel"
                      ],
                      "type": "string"
                    },
                    "room": {
                      "type": "string"
                    },
                    "score": {
                      "type": "number"
                    },
                    "sscFacts": {
                      "type": "string"
                    },
                    "subject": {
                      "type": "string"
                    },
                    "tier": {
                      "enum": [
                        "summary",
                        "original"
                      ],
                      "type": "string"
                    }
                  },
                  "required": [
                    "id",
                    "eventTime"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "results"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_partial_cue"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Discover temporal precedence from audit-event lags.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_precedence",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "targetField": {
            "type": "string"
          },
          "targetValue": {
            "type": "string"
          },
          "windowEnd": {
            "type": "string"
          },
          "windowStart": {
            "type": "string"
          }
        },
        "required": [
          "windowStart",
          "windowEnd",
          "targetField",
          "targetValue"
        ],
        "type": "object"
      },
      "intents": [
        "Discover temporal precedence from audit-event lags."
      ],
      "lens_lane_order": 32,
      "name": "moot_lens_precedence",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "antecedents": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "count": {
                      "type": "integer"
                    },
                    "lagBucket": {
                      "type": "integer"
                    },
                    "source": {
                      "additionalProperties": false,
                      "properties": {
                        "fieldPath": {
                          "type": "string"
                        },
                        "valueRepr": {
                          "type": "string"
                        }
                      },
                      "required": [
                        "fieldPath",
                        "valueRepr"
                      ],
                      "type": "object"
                    }
                  },
                  "required": [
                    "source",
                    "lagBucket",
                    "count"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "entryCount": {
                "type": "integer"
              }
            },
            "required": [
              "entryCount",
              "antecedents"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_precedence"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Detect capture-rhythm patterns from fingerprint bit series.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_rhythm",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "bit": {
            "type": "string"
          },
          "bucketCount": {
            "type": "string"
          },
          "bucketSeconds": {
            "type": "string"
          },
          "endingAt": {
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [
          "bit",
          "bucketSeconds",
          "bucketCount",
          "endingAt"
        ],
        "type": "object"
      },
      "intents": [
        "Detect capture-rhythm patterns from fingerprint bit series."
      ],
      "lens_lane_order": 31,
      "name": "moot_lens_rhythm",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "bucketCount": {
                "type": "integer"
              },
              "periods": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "periodSeconds": {
                      "type": "integer"
                    },
                    "relativeMagnitude": {
                      "type": "number"
                    }
                  },
                  "required": [
                    "periodSeconds",
                    "relativeMagnitude"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "bucketCount",
              "periods"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_rhythm"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Suggest probable successor memories by graph traversal.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_successors",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "anchor_memory_id": {
            "format": "uuid",
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "wing": {
            "type": "string"
          }
        },
        "required": [
          "wing",
          "anchor_memory_id"
        ],
        "type": "object"
      },
      "intents": [
        "Suggest probable successor memories by graph traversal."
      ],
      "lens_lane_order": 27,
      "name": "moot_lens_successors",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "successors": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "eventTime": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "id": {
                      "type": "string"
                    },
                    "weight": {
                      "type": "number"
                    }
                  },
                  "required": [
                    "id",
                    "weight"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "successors"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_successors"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Measure temporal momentum for themes.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_theme_weather",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [
        "Measure temporal momentum for themes."
      ],
      "lens_lane_order": 17,
      "name": "moot_lens_theme_weather",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "weather": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "category": {
                      "type": "string"
                    },
                    "momentum": {
                      "type": "number"
                    }
                  },
                  "required": [
                    "category",
                    "momentum"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "weather"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_theme_weather"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Recall and rank memories by trust signals.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "lens_trust_synthesis",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [
        "Recall and rank memories by trust signals."
      ],
      "lens_lane_order": 24,
      "name": "moot_lens_trust_synthesis",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "calibratedConfidences": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "calibrated": {
                      "type": "number"
                    },
                    "claimed": {
                      "type": "number"
                    },
                    "isCalibrated": {
                      "type": "boolean"
                    }
                  },
                  "required": [
                    "claimed",
                    "calibrated",
                    "isCalibrated"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "context": {
                "additionalProperties": false,
                "properties": {
                  "averageReward": {
                    "type": "number"
                  },
                  "keyInsights": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "patterns": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "recommendations": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "successRate": {
                    "type": "number"
                  },
                  "summary": {
                    "type": "string"
                  }
                },
                "required": [
                  "summary",
                  "patterns",
                  "successRate",
                  "averageReward",
                  "recommendations",
                  "keyInsights"
                ],
                "type": "object"
              },
              "highTrustCount": {
                "type": "integer"
              },
              "rankedIDs": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "bestSpan": {
                      "type": "string"
                    },
                    "eventTime": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "id": {
                      "type": "string"
                    },
                    "subject": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "id"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "context",
              "rankedIDs",
              "highTrustCount"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_lens_trust_synthesis"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Create a directed typed connection between two memories.",
      "destructive": false,
      "effect": "write",
      "example": null,
      "identity": "link_memories",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "confidence": {
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "evidence": {
            "type": "string"
          },
          "from_id": {
            "format": "uuid",
            "type": "string"
          },
          "proposed": {
            "type": "boolean"
          },
          "relationship": {
            "enum": [
              "blocks",
              "contradicts",
              "covers",
              "derives_from",
              "elaborates",
              "exemplifies",
              "extends",
              "precedes",
              "references",
              "refines",
              "relates",
              "responds_to",
              "supersedes",
              "supports",
              "validates"
            ],
            "type": "string"
          },
          "to_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [
          "from_id",
          "to_id",
          "relationship"
        ],
        "type": "object"
      },
      "intents": [
        "create a directed typed connection between two memories"
      ],
      "name": "moot_link_memories",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "lifecycle": {
                "enum": [
                  "active",
                  "proposed",
                  "superseded",
                  "withdrawn"
                ],
                "type": "string"
              },
              "tunnel_id": {
                "format": "uuid",
                "type": "string"
              }
            },
            "required": [
              "tunnel_id"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_link_memories"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "List callable cognition lenses and recipes.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "list_lenses",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "verbose": {
            "type": "boolean"
          }
        },
        "type": "object"
      },
      "intents": [
        "list callable cognition lenses and recipes"
      ],
      "lens_lane_order": 0,
      "name": "moot_list_lenses",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "tools": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "description": {
                      "type": "string"
                    },
                    "input_schema": {
                      "additionalProperties": true,
                      "type": "object"
                    },
                    "name": {
                      "type": "string"
                    },
                    "output_schema": {
                      "additionalProperties": true,
                      "type": "object"
                    }
                  },
                  "required": [
                    "description",
                    "name"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "tools"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_list_lenses"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Browse non-callable recipe records and their callable tools.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "list_recipes",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "verbose": {
            "type": "boolean"
          }
        },
        "type": "object"
      },
      "intents": [
        "browse non-callable recipe records and their callable tools"
      ],
      "lens_lane_order": 1,
      "name": "moot_list_recipes",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "recipes": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "description": {
                      "type": "string"
                    },
                    "name": {
                      "type": "string"
                    },
                    "required_capabilities": {
                      "items": {
                        "type": "string"
                      },
                      "type": "array"
                    },
                    "version": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "description",
                    "name",
                    "version"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "signals": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "availability": {
                      "enum": [
                        "available",
                        "missing",
                        "dirty",
                        "unsupported",
                        "blocked"
                      ],
                      "type": "string"
                    },
                    "kind": {
                      "enum": [
                        "dense",
                        "centroid",
                        "topic",
                        "lexicon"
                      ],
                      "type": "string"
                    },
                    "model": {
                      "type": "string"
                    },
                    "reason": {
                      "type": "string"
                    },
                    "resolvedModelID": {
                      "type": "string"
                    },
                    "resultKind": {
                      "enum": [
                        "sources",
                        "containers",
                        "terms"
                      ],
                      "type": "string"
                    },
                    "supportedScopes": {
                      "items": {
                        "type": "string"
                      },
                      "type": "array"
                    }
                  },
                  "required": [
                    "availability",
                    "kind",
                    "model",
                    "resolvedModelID",
                    "resultKind",
                    "supportedScopes"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "recipes",
              "signals"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_list_recipes"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Fetch one or a bounded batch of authorized memories by UUID.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "memory_get",
      "input_schema": {
        "additionalProperties": false,
        "oneOf": [
          {
            "not": {
              "required": [
                "memory_ids"
              ]
            },
            "required": [
              "memory_id"
            ]
          },
          {
            "not": {
              "required": [
                "memory_id"
              ]
            },
            "required": [
              "memory_ids"
            ]
          }
        ],
        "properties": {
          "depth": {
            "description": "skim returns a source-order distilled preview with a 512 UTF-8 byte target; intact groups may exceed it. Fetch distilled or full for the remainder.",
            "enum": [
              "subject",
              "distilled",
              "skim",
              "full"
            ],
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "memory_id": {
            "format": "uuid",
            "type": "string"
          },
          "memory_ids": {
            "items": {
              "format": "uuid",
              "type": "string"
            },
            "maxItems": 50,
            "minItems": 1,
            "type": "array",
            "uniqueItems": true
          }
        },
        "type": "object"
      },
      "intents": [
        "get memory",
        "fetch memory"
      ],
      "name": "moot_memory_get",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "memories": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "confirmation": {
                      "type": "string"
                    },
                    "content": {
                      "type": "string"
                    },
                    "distilled": {
                      "type": "string"
                    },
                    "event_time": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "exportability": {
                      "type": "string"
                    },
                    "fetch": {
                      "additionalProperties": false,
                      "properties": {
                        "arguments": {
                          "additionalProperties": false,
                          "properties": {
                            "memory_id": {
                              "format": "uuid",
                              "type": "string"
                            }
                          },
                          "required": [
                            "memory_id"
                          ],
                          "type": "object"
                        },
                        "tool": {
                          "const": "moot_memory_get"
                        }
                      },
                      "required": [
                        "tool",
                        "arguments"
                      ],
                      "type": "object"
                    },
                    "filed_at": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "lineage_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "memory_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "placement": {
                      "additionalProperties": false,
                      "properties": {
                        "room": {
                          "type": "string"
                        },
                        "wing": {
                          "type": "string"
                        }
                      },
                      "required": [
                        "wing",
                        "room"
                      ],
                      "type": "object"
                    },
                    "sensitivity": {
                      "type": "string"
                    },
                    "skim": {
                      "additionalProperties": false,
                      "properties": {
                        "budgetHonored": {
                          "type": "boolean"
                        },
                        "complete": {
                          "type": "boolean"
                        },
                        "savings": {
                          "type": "string"
                        },
                        "text": {
                          "type": "string"
                        }
                      },
                      "required": [
                        "text",
                        "complete",
                        "budgetHonored",
                        "savings"
                      ],
                      "type": "object"
                    },
                    "state": {
                      "type": "string"
                    },
                    "subject": {
                      "type": "string"
                    },
                    "trust": {
                      "type": "string"
                    },
                    "tunnels": {
                      "items": {
                        "additionalProperties": false,
                        "properties": {
                          "far_endpoint_id": {
                            "format": "uuid",
                            "type": "string"
                          },
                          "kind": {
                            "type": "string"
                          },
                          "lifecycle": {
                            "type": "string"
                          },
                          "tunnel_id": {
                            "format": "uuid",
                            "type": "string"
                          }
                        },
                        "required": [
                          "tunnel_id",
                          "kind",
                          "lifecycle"
                        ],
                        "type": "object"
                      },
                      "type": "array"
                    }
                  },
                  "required": [
                    "memory_id",
                    "fetch"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "memories"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_memory_get"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Enumerate a complete authorized structural memory inventory with revision-bound pagination.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "memory_list",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "cursor": {
            "minLength": 1,
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "filter": {
            "enum": [
              "missing_subject",
              "exportable"
            ],
            "type": "string"
          },
          "limit": {
            "maximum": 200,
            "minimum": 1,
            "type": "integer"
          },
          "room": {
            "type": "string"
          },
          "wing": {
            "minLength": 1,
            "type": "string"
          }
        },
        "required": [
          "wing"
        ],
        "type": "object"
      },
      "intents": [
        "list memories",
        "enumerate memory"
      ],
      "name": "moot_memory_list",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "has_more": {
                "type": "boolean"
              },
              "memories": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "context": {
                      "type": "string"
                    },
                    "event_time": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "fetch": {
                      "additionalProperties": false,
                      "properties": {
                        "arguments": {
                          "additionalProperties": false,
                          "properties": {
                            "memory_id": {
                              "format": "uuid",
                              "type": "string"
                            }
                          },
                          "required": [
                            "memory_id"
                          ],
                          "type": "object"
                        },
                        "tool": {
                          "const": "moot_memory_get"
                        }
                      },
                      "required": [
                        "tool",
                        "arguments"
                      ],
                      "type": "object"
                    },
                    "memory_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "provenance": {
                      "type": "string"
                    },
                    "score": {
                      "type": "number"
                    },
                    "subject": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "memory_id",
                    "event_time",
                    "fetch"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "next_cursor": {
                "type": "string"
              },
              "revision": {
                "type": "string"
              }
            },
            "required": [
              "memories",
              "has_more",
              "revision"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_memory_list"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Find previous conversations containing the answer to a question, including earlier decisions and troubleshooting.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "transcript_recall",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "query": {
            "minLength": 1,
            "type": "string"
          }
        },
        "required": [
          "query"
        ],
        "type": "object"
      },
      "intents": [
        "recall transcript",
        "search conversation"
      ],
      "name": "moot_memory_recall_transcript",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "matches": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "event_time": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "excerpt": {
                      "type": "string"
                    },
                    "fetch": {
                      "additionalProperties": false,
                      "properties": {
                        "arguments": {
                          "additionalProperties": false,
                          "properties": {
                            "memory_id": {
                              "format": "uuid",
                              "type": "string"
                            }
                          },
                          "required": [
                            "memory_id"
                          ],
                          "type": "object"
                        },
                        "tool": {
                          "const": "moot_memory_get"
                        }
                      },
                      "required": [
                        "tool",
                        "arguments"
                      ],
                      "type": "object"
                    },
                    "memory_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "room": {
                      "type": "string"
                    },
                    "score": {
                      "type": "number"
                    }
                  },
                  "required": [
                    "memory_id",
                    "room",
                    "excerpt",
                    "score",
                    "fetch"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "strict_rerank": {
                "additionalProperties": false,
                "properties": {
                  "classifier_model_revision": {
                    "type": "string"
                  },
                  "classifier_profile": {
                    "type": "string"
                  },
                  "encoder_model_id": {
                    "type": "string"
                  },
                  "encoder_model_version": {
                    "type": "string"
                  },
                  "fresh_head_candidates": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "freshness_verified": {
                    "type": "boolean"
                  },
                  "head": {
                    "minimum": 1,
                    "type": "integer"
                  },
                  "policy_version": {
                    "type": "string"
                  },
                  "pool": {
                    "minimum": 1,
                    "type": "integer"
                  },
                  "query_dimension": {
                    "minimum": 1,
                    "type": "integer"
                  },
                  "reason": {
                    "type": "string"
                  },
                  "rrf_k": {
                    "minimum": 1,
                    "type": "integer"
                  },
                  "scored_head_candidates": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "serving_generation": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "spans": {
                    "minimum": 1,
                    "type": "integer"
                  },
                  "status": {
                    "enum": [
                      "applied",
                      "unavailable"
                    ],
                    "type": "string"
                  }
                },
                "required": [
                  "status",
                  "policy_version",
                  "fresh_head_candidates",
                  "scored_head_candidates",
                  "freshness_verified"
                ],
                "type": "object"
              }
            },
            "required": [
              "matches",
              "strict_rerank"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_memory_recall_transcript"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Search memories by a query or an anchor, returning compact authorized rows.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "memory_search",
      "input_schema": {
        "additionalProperties": false,
        "oneOf": [
          {
            "not": {
              "required": [
                "near"
              ]
            },
            "required": [
              "query"
            ]
          },
          {
            "not": {
              "required": [
                "query"
              ]
            },
            "required": [
              "near"
            ]
          }
        ],
        "properties": {
          "answer": {
            "description": "Response shape adjective. \"never\" (default) returns dense rows only. \"always\" composes an answer block and rows (requires estate content). \"auto\" lets the server choose the response level by confidence gate (L0 answer-only, L1 answer+rows, or rowsOnly).",
            "enum": [
              "never",
              "always",
              "auto"
            ],
            "type": "string"
          },
          "door": {
            "description": "Scoring strategy adjective. 'guess' reads the optimizer-provisioned A1 per-corpus config. Direct values (rrf, matrixAware, raw, discriminative) override it. Absent falls through to scoring, then A1 manifest, then matrixAware.",
            "enum": [
              "guess",
              "raw",
              "rrf",
              "matrixAware",
              "discriminative"
            ],
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "explain": {
            "description": "Opt-in flag. When true, appends a discrimination: control line when recall confidence is low or medium, surfacing how clearly the top result separates from the field. Absent or false suppresses the line.",
            "type": "boolean"
          },
          "filter": {
            "description": "Scope recall by confirmation state or feature flag. 'pinned' constrains to user-pinned memories. Composable with wing and media_type.",
            "enum": [
              "unconfirmed",
              "userConfirmed",
              "exportable",
              "contained",
              "pinned"
            ],
            "type": "string"
          },
          "formula": {
            "type": "string"
          },
          "formula_params": {
            "type": "object"
          },
          "frontier_k": {
            "minimum": 1,
            "type": "integer"
          },
          "limit": {
            "maximum": 500,
            "minimum": 1,
            "type": "integer"
          },
          "media_type": {
            "enum": [
              "voice",
              "image"
            ],
            "type": "string"
          },
          "near": {
            "format": "uuid",
            "type": "string"
          },
          "ordering": {
            "description": "Result ordering. 'byRelevanceDesc' routes through the scored recall pipeline (results are relevance-ordered by score). 'byEventTimeDesc' (default), 'byEventTimeAsc', 'byRoomAsc' use the LocusKit ordering field.",
            "enum": [
              "byEventTimeDesc",
              "byEventTimeAsc",
              "byRoomAsc",
              "byRelevanceDesc"
            ],
            "type": "string"
          },
          "query": {
            "type": "string"
          },
          "scoring": {
            "enum": [
              "raw",
              "rrf",
              "matrixAware",
              "discriminative"
            ],
            "type": "string"
          },
          "wing": {
            "type": "string"
          }
        },
        "type": "object"
      },
      "intents": [
        "search memory",
        "recall"
      ],
      "name": "moot_memory_search",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "answer": {
                "additionalProperties": false,
                "properties": {
                  "citations": {
                    "items": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "confidence": {
                    "enum": [
                      "confident",
                      "intermediate"
                    ],
                    "type": "string"
                  },
                  "signals": {
                    "additionalProperties": false,
                    "properties": {
                      "containment": {
                        "type": "boolean"
                      },
                      "dense_spread": {
                        "type": "number"
                      },
                      "lane_agreement": {
                        "type": "number"
                      },
                      "margin": {
                        "type": "number"
                      }
                    },
                    "required": [
                      "margin",
                      "lane_agreement",
                      "dense_spread",
                      "containment"
                    ],
                    "type": "object"
                  },
                  "text": {
                    "type": "string"
                  }
                },
                "required": [
                  "text",
                  "confidence",
                  "citations",
                  "signals"
                ],
                "type": "object"
              },
              "results": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "context": {
                      "type": "string"
                    },
                    "event_time": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "excerpt": {
                      "maxLength": 512,
                      "type": "string"
                    },
                    "fetch": {
                      "additionalProperties": false,
                      "properties": {
                        "arguments": {
                          "additionalProperties": false,
                          "properties": {
                            "memory_id": {
                              "format": "uuid",
                              "type": "string"
                            }
                          },
                          "required": [
                            "memory_id"
                          ],
                          "type": "object"
                        },
                        "tool": {
                          "const": "moot_memory_get"
                        }
                      },
                      "required": [
                        "tool",
                        "arguments"
                      ],
                      "type": "object"
                    },
                    "memory_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "provenance": {
                      "type": "string"
                    },
                    "score": {
                      "type": "number"
                    },
                    "subject": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "memory_id",
                    "event_time",
                    "fetch"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "results"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_memory_search"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Confirm one previously returned migration candidate, or discard disqualified candidates when no winner is named.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "migration_confirm",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "discard_branch_ids": {
            "items": {
              "format": "uuid",
              "type": "string"
            },
            "type": "array"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "winner_branch_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "type": "object"
      },
      "intents": [
        "Confirm one previously returned migration candidate, or discard disqualified candidates when no winner is named."
      ],
      "name": "moot_migration_confirm",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "discard_outcomes": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "branch_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "status": {
                      "enum": [
                        "discarded",
                        "already_discarded",
                        "winner_skipped",
                        "unknown",
                        "failed"
                      ],
                      "type": "string"
                    }
                  },
                  "required": [
                    "branch_id",
                    "status"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "status": {
                "enum": [
                  "promoted",
                  "discarded"
                ],
                "type": "string"
              }
            },
            "required": [
              "status",
              "discard_outcomes"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_migration_confirm"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Evaluate migration plans and return candidates for a separate confirmation.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "migration_run",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "corpusName": {
            "type": "string"
          },
          "entries": {
            "type": "array"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "plans": {
            "type": "array"
          }
        },
        "required": [
          "corpusName",
          "entries",
          "plans"
        ],
        "type": "object"
      },
      "intents": [
        "Evaluate migration plans and return candidates for a separate confirmation."
      ],
      "name": "moot_migration_run",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "disqualified": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "branch_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "lost_concepts": {
                      "items": {
                        "type": "string"
                      },
                      "type": "array"
                    },
                    "plan_name": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "branch_id",
                    "plan_name",
                    "lost_concepts"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "rankings": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "branch_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "combined_score": {
                      "type": "number"
                    },
                    "mean_reciprocal_rank": {
                      "type": "number"
                    },
                    "plan_name": {
                      "type": "string"
                    },
                    "recall_overlap": {
                      "type": "number"
                    }
                  },
                  "required": [
                    "branch_id",
                    "plan_name",
                    "combined_score",
                    "recall_overlap",
                    "mean_reciprocal_rank"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "reports": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "branch_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "evaluated_at": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "mean_reciprocal_rank": {
                      "type": "number"
                    },
                    "new_in_branch": {
                      "items": {
                        "type": "string"
                      },
                      "type": "array"
                    },
                    "not_found_in_branch": {
                      "items": {
                        "type": "string"
                      },
                      "type": "array"
                    },
                    "query_count": {
                      "minimum": 0,
                      "type": "integer"
                    },
                    "recall_overlap": {
                      "type": "number"
                    },
                    "recall_precision": {
                      "type": "number"
                    }
                  },
                  "required": [
                    "branch_id",
                    "query_count",
                    "recall_overlap",
                    "recall_precision",
                    "mean_reciprocal_rank",
                    "not_found_in_branch",
                    "new_in_branch",
                    "evaluated_at"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "winner_branch_id": {
                "format": "uuid",
                "type": "string"
              }
            },
            "required": [
              "reports",
              "rankings",
              "disqualified"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_migration_run"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Set daemon telemetry monitoring and return only its confirmed effective state.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "monitoring_set",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "enabled": {
            "type": "boolean"
          }
        },
        "required": [
          "enabled"
        ],
        "type": "object"
      },
      "intents": [
        "set monitoring",
        "enable monitoring",
        "disable monitoring"
      ],
      "name": "moot_monitoring_set",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {},
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_monitoring_set"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Inspect the current daemon telemetry monitoring state.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "monitoring_status",
      "input_schema": {
        "additionalProperties": false,
        "properties": {},
        "type": "object"
      },
      "intents": [
        "monitoring status"
      ],
      "name": "moot_monitoring_status",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "monitoring": {
                "enum": [
                  "enabled",
                  "disabled",
                  "unavailable"
                ],
                "type": "string"
              }
            },
            "required": [
              "monitoring"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_monitoring_status"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Move one memory to an explicit wing and room.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "move_memory",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "memory_id": {
            "format": "uuid",
            "type": "string"
          },
          "room": {
            "type": "string"
          },
          "wing": {
            "type": "string"
          }
        },
        "required": [
          "memory_id",
          "wing",
          "room"
        ],
        "type": "object"
      },
      "intents": [
        "move one memory to an explicit wing and room"
      ],
      "name": "moot_move_memory",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {},
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_move_memory"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Import a MemPalace root containing palace/chroma.sqlite3 into the selected estate.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "palace_import",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "mode": {
            "enum": [
              "foreground",
              "background"
            ],
            "type": "string"
          },
          "palace_path": {
            "type": "string"
          },
          "topics": {
            "enum": [
              "cycle",
              "now"
            ],
            "type": "string"
          }
        },
        "required": [
          "palace_path"
        ],
        "type": "object"
      },
      "intents": [
        "Import a MemPalace root containing palace/chroma.sqlite3 into the selected estate."
      ],
      "name": "moot_palace_import",
      "open_world": true,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "drawers_skipped_partial_write": {
                "minimum": 0,
                "type": "integer"
              },
              "drawers_skipped_tombstoned": {
                "minimum": 0,
                "type": "integer"
              },
              "drawers_skipped_unchanged": {
                "minimum": 0,
                "type": "integer"
              },
              "drawers_updated": {
                "minimum": 0,
                "type": "integer"
              },
              "drawers_written": {
                "minimum": 0,
                "type": "integer"
              },
              "enqueued_for_encode": {
                "minimum": 0,
                "type": "integer"
              },
              "fdc_classified": {
                "minimum": 0,
                "type": "integer"
              },
              "fdc_unclassified": {
                "minimum": 0,
                "type": "integer"
              },
              "fields_dropped": {
                "additionalProperties": {
                  "minimum": 0,
                  "type": "integer"
                },
                "type": "object"
              },
              "items_skipped": {
                "minimum": 0,
                "type": "integer"
              },
              "maintenance": {
                "additionalProperties": false,
                "properties": {
                  "completed": {
                    "type": "boolean"
                  },
                  "failure": {
                    "type": "string"
                  },
                  "lanes": {
                    "enum": [
                      "all",
                      "dense"
                    ],
                    "type": "string"
                  },
                  "lexicon_wing_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "lexicon_wings": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "lsa_lane": {
                    "enum": [
                      "disabled"
                    ],
                    "type": "string"
                  },
                  "owed_signal_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "owed_signals": {
                    "items": {
                      "additionalProperties": false,
                      "properties": {
                        "lane": {
                          "enum": [
                            "lsa",
                            "lexicon",
                            "topics"
                          ],
                          "type": "string"
                        },
                        "reason": {
                          "type": "string"
                        },
                        "scope_id": {
                          "type": "string"
                        }
                      },
                      "required": [
                        "lane",
                        "reason",
                        "scope_id"
                      ],
                      "type": "object"
                    },
                    "type": "array"
                  },
                  "owed_topic_room_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "owed_topic_rooms": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "rebuilt_wing_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "rebuilt_wings": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "scope": {
                    "enum": [
                      "estate",
                      "wing",
                      "import"
                    ],
                    "type": "string"
                  },
                  "topic_room_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "topic_rooms": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "topics": {
                    "enum": [
                      "cycle",
                      "now"
                    ],
                    "type": "string"
                  },
                  "touched_wing_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "touched_wings": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  }
                },
                "required": [
                  "completed",
                  "lanes",
                  "lexicon_wing_count",
                  "lexicon_wings",
                  "owed_topic_room_count",
                  "owed_topic_rooms",
                  "rebuilt_wing_count",
                  "rebuilt_wings",
                  "scope",
                  "topic_room_count",
                  "topic_rooms",
                  "touched_wing_count",
                  "touched_wings"
                ],
                "type": "object"
              },
              "tunnels_created": {
                "minimum": 0,
                "type": "integer"
              }
            },
            "required": [
              "drawers_written",
              "drawers_updated",
              "drawers_skipped_unchanged",
              "drawers_skipped_tombstoned",
              "drawers_skipped_partial_write",
              "tunnels_created",
              "items_skipped",
              "fdc_classified",
              "fdc_unclassified",
              "fields_dropped",
              "enqueued_for_encode"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_palace_import"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": [
        "vault"
      ]
    },
    {
      "description": "Resolve explicitly selected contradiction candidates without rerunning analysis.",
      "destructive": false,
      "effect": "write",
      "example": null,
      "identity": "propose_contradictions",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "analysis_ref": {
            "minLength": 1,
            "type": "string"
          },
          "candidate_ids": {
            "items": {
              "minLength": 1,
              "type": "string"
            },
            "maxItems": 1000,
            "minItems": 1,
            "type": "array",
            "uniqueItems": true
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [
          "analysis_ref",
          "candidate_ids"
        ],
        "type": "object"
      },
      "intents": [
        "Resolve explicitly selected contradiction candidates without rerunning analysis."
      ],
      "name": "moot_propose_contradictions",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "candidates": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "lifecycle": {
                      "type": "string"
                    },
                    "status": {
                      "enum": [
                        "created",
                        "existing",
                        "settled"
                      ],
                      "type": "string"
                    },
                    "tunnel_id": {
                      "format": "uuid",
                      "type": "string"
                    }
                  },
                  "required": [
                    "status"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "expires_at": {
                "format": "date-time",
                "type": "string"
              }
            },
            "required": [
              "expires_at",
              "candidates"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_propose_contradictions"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Read authorized journal entries in recorded order.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "read_journal",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "after": {
            "type": "string"
          },
          "before": {
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          }
        },
        "type": "object"
      },
      "intents": [
        "Read authorized journal entries in recorded order."
      ],
      "name": "moot_read_journal",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "entries": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "agent_name": {
                      "type": "string"
                    },
                    "entry": {
                      "type": "string"
                    },
                    "written_at": {
                      "format": "date-time",
                      "type": "string"
                    }
                  },
                  "required": [
                    "agent_name",
                    "entry",
                    "written_at"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "entries"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_read_journal"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Inspect background rebuild progress.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "rebuild_status",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "type": "object"
      },
      "intents": [
        "rebuild status",
        "background rebuild"
      ],
      "name": "moot_rebuild_status",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "last_maintenance": {
                "additionalProperties": false,
                "properties": {
                  "completed": {
                    "type": "boolean"
                  },
                  "failure": {
                    "type": "string"
                  },
                  "lanes": {
                    "enum": [
                      "all",
                      "dense"
                    ],
                    "type": "string"
                  },
                  "lexicon_wing_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "lexicon_wings": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "lsa_lane": {
                    "enum": [
                      "disabled"
                    ],
                    "type": "string"
                  },
                  "owed_signal_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "owed_signals": {
                    "items": {
                      "additionalProperties": false,
                      "properties": {
                        "lane": {
                          "enum": [
                            "lsa",
                            "lexicon",
                            "topics"
                          ],
                          "type": "string"
                        },
                        "reason": {
                          "type": "string"
                        },
                        "scope_id": {
                          "type": "string"
                        }
                      },
                      "required": [
                        "lane",
                        "reason",
                        "scope_id"
                      ],
                      "type": "object"
                    },
                    "type": "array"
                  },
                  "owed_topic_room_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "owed_topic_rooms": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "rebuilt_wing_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "rebuilt_wings": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "scope": {
                    "enum": [
                      "estate",
                      "wing",
                      "import"
                    ],
                    "type": "string"
                  },
                  "topic_room_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "topic_rooms": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "topics": {
                    "enum": [
                      "cycle",
                      "now"
                    ],
                    "type": "string"
                  },
                  "touched_wing_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "touched_wings": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  }
                },
                "required": [
                  "completed",
                  "lanes",
                  "lexicon_wing_count",
                  "lexicon_wings",
                  "owed_topic_room_count",
                  "owed_topic_rooms",
                  "rebuilt_wing_count",
                  "rebuilt_wings",
                  "scope",
                  "topic_room_count",
                  "topic_rooms",
                  "topics",
                  "touched_wing_count",
                  "touched_wings"
                ],
                "type": "object"
              },
              "matrix": {
                "additionalProperties": false,
                "properties": {
                  "generation": {
                    "type": [
                      "string",
                      "null"
                    ]
                  },
                  "migration_phase": {
                    "type": "string"
                  },
                  "phase": {
                    "enum": [
                      "idle",
                      "queued",
                      "running",
                      "deferred",
                      "failed"
                    ],
                    "type": "string"
                  },
                  "reason": {
                    "type": [
                      "string",
                      "null"
                    ]
                  },
                  "reclaimed_bytes": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "watermark": {
                    "type": "string"
                  }
                },
                "required": [
                  "generation",
                  "migration_phase",
                  "phase",
                  "reason",
                  "reclaimed_bytes",
                  "watermark"
                ],
                "type": "object"
              },
              "progress": {
                "additionalProperties": false,
                "properties": {
                  "done": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "model_id": {
                    "type": "string"
                  },
                  "phase": {
                    "enum": [
                      "training",
                      "re-embedding",
                      "publishing"
                    ],
                    "type": "string"
                  },
                  "total": {
                    "minimum": 0,
                    "type": "integer"
                  }
                },
                "required": [
                  "done",
                  "model_id",
                  "phase",
                  "total"
                ],
                "type": "object"
              },
              "state": {
                "enum": [
                  "running",
                  "idle"
                ],
                "type": "string"
              }
            },
            "required": [
              "state"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_rebuild_status"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Set how the server's cross-encoder re-ranker picks its candidates: `score` takes them by their retrieval score, `legacy` by their best rank in any lane (the round robin). Saves the pick for every later recall on this server and reports it read back. A frozen server refuses it.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "recall_candidate_pick_set",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "candidate_pick": {
            "enum": [
              "score",
              "legacy"
            ],
            "type": "string"
          }
        },
        "required": [
          "candidate_pick"
        ],
        "type": "object"
      },
      "intents": [
        "set candidate pick"
      ],
      "name": "moot_recall_candidate_pick_set",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "origin": {
                "enum": [
                  "setting",
                  "default"
                ],
                "type": "string"
              },
              "persisted": {
                "enum": [
                  "score",
                  "legacy",
                  "refused"
                ],
                "type": "string"
              }
            },
            "required": [
              "origin"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_recall_candidate_pick_set"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Show how the server's cross-encoder re-ranker picks its candidates in force (score or legacy; unset means score) and, when the estate's preferences hold another pick, that pick, which the server takes at its next start.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "recall_candidate_pick_status",
      "input_schema": {
        "additionalProperties": false,
        "properties": {},
        "type": "object"
      },
      "intents": [
        "show candidate pick",
        "candidate pick status"
      ],
      "name": "moot_recall_candidate_pick_status",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "candidate_pick": {
                "enum": [
                  "score",
                  "legacy"
                ],
                "type": "string"
              },
              "origin": {
                "enum": [
                  "setting",
                  "default"
                ],
                "type": "string"
              },
              "persisted": {
                "enum": [
                  "score",
                  "legacy",
                  "refused"
                ],
                "type": "string"
              }
            },
            "required": [
              "candidate_pick",
              "origin"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_recall_candidate_pick_status"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Composed recall: one call names the operator for each step, with no presets. `gather` collects memory sets: `{search: {door, query?, limit}}` runs an existing recall door, `{chain: {anchor_memory_id | anchor_memory_ids, kinds, direction, depth}}` walks tunnels of the named kinds out of anchor memories; the sets combine by `union`, `intersect` or `feed` (each source scoped to the previous set). `sequence` orders the bounded rows by `event_time` or `{chain_position: kind}`, splits them into units (`whole`, `room_change`, `{time_gap: seconds}`, `{chain_break: kind}`) and orders the units by `first_time` or `last_time`. `select` scores each unit per signal (`bm25`, `span`, `fact`; one column each, never fused), keeps units by `thresholds` (`floor`, `top_n`, `top_band`, `time_window`, `last_units`; membership only, the order stays the sequence's), applies explicit `supersedes` revisions when `revisions` is true, and picks `latest`, `trace` or `change`. The picked units return whole and in order, each within `unit_budget_chars` (10000 when omitted); `limit` is the number of units (1 when omitted). `end_date` is the as-of bound. Each row is one returned member with its `unit` index, the unit's `scores` and the unit that revises it (`replacedBy`); `meta.composed` carries the per-stage counts. `gather`, `sequence.key` and `select.pick` are required.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "recall_composed",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "combine": {
            "enum": [
              "union",
              "intersect",
              "feed"
            ],
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "gather": {
            "items": {
              "oneOf": [
                {
                  "additionalProperties": false,
                  "properties": {
                    "search": {
                      "additionalProperties": false,
                      "properties": {
                        "door": {
                          "minLength": 1,
                          "pattern": "\\S",
                          "type": "string"
                        },
                        "limit": {
                          "maximum": 500,
                          "minimum": 1,
                          "type": "integer"
                        },
                        "query": {
                          "type": "string"
                        }
                      },
                      "required": [
                        "door",
                        "limit"
                      ],
                      "type": "object"
                    }
                  },
                  "required": [
                    "search"
                  ],
                  "type": "object"
                },
                {
                  "additionalProperties": false,
                  "properties": {
                    "chain": {
                      "additionalProperties": false,
                      "properties": {
                        "anchor_memory_id": {
                          "format": "uuid",
                          "type": "string"
                        },
                        "anchor_memory_ids": {
                          "items": {
                            "format": "uuid",
                            "type": "string"
                          },
                          "minItems": 1,
                          "type": "array"
                        },
                        "depth": {
                          "minimum": 1,
                          "type": "integer"
                        },
                        "direction": {
                          "enum": [
                            "outgoing",
                            "incoming",
                            "both"
                          ],
                          "type": "string"
                        },
                        "kinds": {
                          "items": {
                            "enum": [
                              "supersedes",
                              "references",
                              "blocks",
                              "validates",
                              "contradicts",
                              "derives_from",
                              "covers",
                              "elaborates",
                              "responds_to",
                              "parent"
                            ],
                            "type": "string"
                          },
                          "minItems": 1,
                          "type": "array"
                        }
                      },
                      "required": [
                        "kinds",
                        "direction",
                        "depth"
                      ],
                      "type": "object"
                    }
                  },
                  "required": [
                    "chain"
                  ],
                  "type": "object"
                }
              ]
            },
            "minItems": 1,
            "type": "array"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "query": {
            "type": "string"
          },
          "select": {
            "additionalProperties": false,
            "properties": {
              "aggregate": {
                "enum": [
                  "max",
                  "sum",
                  "mean"
                ],
                "type": "string"
              },
              "pick": {
                "enum": [
                  "latest",
                  "trace",
                  "change"
                ],
                "type": "string"
              },
              "revisions": {
                "type": "boolean"
              },
              "score": {
                "items": {
                  "enum": [
                    "bm25",
                    "span",
                    "fact"
                  ],
                  "type": "string"
                },
                "type": "array"
              },
              "thresholds": {
                "items": {
                  "oneOf": [
                    {
                      "additionalProperties": false,
                      "properties": {
                        "floor": {
                          "additionalProperties": false,
                          "properties": {
                            "signal": {
                              "enum": [
                                "bm25",
                                "span",
                                "fact"
                              ],
                              "type": "string"
                            },
                            "value": {
                              "type": "number"
                            }
                          },
                          "required": [
                            "signal",
                            "value"
                          ],
                          "type": "object"
                        }
                      },
                      "required": [
                        "floor"
                      ],
                      "type": "object"
                    },
                    {
                      "additionalProperties": false,
                      "properties": {
                        "top_n": {
                          "additionalProperties": false,
                          "properties": {
                            "n": {
                              "minimum": 1,
                              "type": "integer"
                            },
                            "signal": {
                              "enum": [
                                "bm25",
                                "span",
                                "fact"
                              ],
                              "type": "string"
                            }
                          },
                          "required": [
                            "signal",
                            "n"
                          ],
                          "type": "object"
                        }
                      },
                      "required": [
                        "top_n"
                      ],
                      "type": "object"
                    },
                    {
                      "additionalProperties": false,
                      "properties": {
                        "top_band": {
                          "additionalProperties": false,
                          "properties": {
                            "fraction": {
                              "maximum": 1,
                              "minimum": 0,
                              "type": "number"
                            },
                            "signal": {
                              "enum": [
                                "bm25",
                                "span",
                                "fact"
                              ],
                              "type": "string"
                            }
                          },
                          "required": [
                            "signal",
                            "fraction"
                          ],
                          "type": "object"
                        }
                      },
                      "required": [
                        "top_band"
                      ],
                      "type": "object"
                    },
                    {
                      "additionalProperties": false,
                      "properties": {
                        "time_window": {
                          "minimum": 1,
                          "type": "integer"
                        }
                      },
                      "required": [
                        "time_window"
                      ],
                      "type": "object"
                    },
                    {
                      "additionalProperties": false,
                      "properties": {
                        "last_units": {
                          "minimum": 1,
                          "type": "integer"
                        }
                      },
                      "required": [
                        "last_units"
                      ],
                      "type": "object"
                    }
                  ]
                },
                "type": "array"
              }
            },
            "required": [
              "pick"
            ],
            "type": "object"
          },
          "sequence": {
            "additionalProperties": false,
            "properties": {
              "key": {
                "oneOf": [
                  {
                    "enum": [
                      "event_time"
                    ],
                    "type": "string"
                  },
                  {
                    "additionalProperties": false,
                    "properties": {
                      "chain_position": {
                        "enum": [
                          "supersedes",
                          "references",
                          "blocks",
                          "validates",
                          "contradicts",
                          "derives_from",
                          "covers",
                          "elaborates",
                          "responds_to",
                          "parent"
                        ],
                        "type": "string"
                      }
                    },
                    "required": [
                      "chain_position"
                    ],
                    "type": "object"
                  }
                ]
              },
              "newest_first": {
                "type": "boolean"
              },
              "split": {
                "oneOf": [
                  {
                    "enum": [
                      "whole",
                      "room_change"
                    ],
                    "type": "string"
                  },
                  {
                    "additionalProperties": false,
                    "properties": {
                      "time_gap": {
                        "minimum": 1,
                        "type": "integer"
                      }
                    },
                    "required": [
                      "time_gap"
                    ],
                    "type": "object"
                  },
                  {
                    "additionalProperties": false,
                    "properties": {
                      "chain_break": {
                        "enum": [
                          "supersedes",
                          "references",
                          "blocks",
                          "validates",
                          "contradicts",
                          "derives_from",
                          "covers",
                          "elaborates",
                          "responds_to",
                          "parent"
                        ],
                        "type": "string"
                      }
                    },
                    "required": [
                      "chain_break"
                    ],
                    "type": "object"
                  }
                ]
              },
              "unit_order": {
                "enum": [
                  "first_time",
                  "last_time"
                ],
                "type": "string"
              }
            },
            "required": [
              "key"
            ],
            "type": "object"
          },
          "unit_budget_chars": {
            "minimum": 1,
            "type": "integer"
          },
          "wing": {
            "type": "string"
          }
        },
        "required": [
          "query",
          "gather",
          "sequence",
          "select"
        ],
        "type": "object"
      },
      "intents": [
        "Recall the latest version, every version, or the last change of something for an anchor memory as of a time, naming the operator for each step."
      ],
      "lens_lane_order": 8,
      "name": "moot_recall_composed",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "results": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "bestSpan": {
                      "type": "string"
                    },
                    "eventTime": {
                      "type": "string"
                    },
                    "id": {
                      "type": "string"
                    },
                    "replacedBy": {
                      "minimum": 0,
                      "type": "integer"
                    },
                    "retrievalSource": {
                      "enum": [
                        "composed"
                      ],
                      "type": "string"
                    },
                    "room": {
                      "type": "string"
                    },
                    "scores": {
                      "additionalProperties": {
                        "type": "number"
                      },
                      "type": "object"
                    },
                    "sscFacts": {
                      "type": "string"
                    },
                    "subject": {
                      "type": "string"
                    },
                    "unit": {
                      "minimum": 0,
                      "type": "integer"
                    }
                  },
                  "required": [
                    "id",
                    "eventTime",
                    "retrievalSource",
                    "unit",
                    "scores"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "results"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_recall_composed"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Recall through the connection graph: an ordinary search for the query finds anchor memories, a random walk with restart follows tunnels and associations out from the top three anchors, and the memories the walk keeps reaching are fused with the anchors by rank. Walked memories rank by how often the walk reached them, not by their text; each row says whether it came from the anchor search, the walk, or both. `wing` scopes the walk only; `depth` is the walk length per anchor in steps, 4000 when omitted, at most 50000.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "recall_connected",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "depth": {
            "minimum": 1,
            "type": "integer"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "filter": {
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "query": {
            "type": "string"
          },
          "wing": {
            "type": "string"
          }
        },
        "required": [
          "query"
        ],
        "type": "object"
      },
      "intents": [
        "Recall memories connected by tunnels to the memories a search finds."
      ],
      "lens_lane_order": 6,
      "name": "moot_recall_connected",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "capabilities": {
                "additionalProperties": false,
                "properties": {
                  "discrimination": {
                    "enum": [
                      "low",
                      "medium"
                    ],
                    "type": "string"
                  },
                  "temporal": {
                    "additionalProperties": false,
                    "properties": {
                      "from": {
                        "type": "string"
                      },
                      "grab": {
                        "enum": [
                          "pool",
                          "dated"
                        ],
                        "type": "string"
                      },
                      "mode": {
                        "enum": [
                          "loose",
                          "tight"
                        ],
                        "type": "string"
                      },
                      "source": {
                        "type": "string"
                      },
                      "to": {
                        "type": "string"
                      },
                      "widenedDays": {
                        "type": "integer"
                      }
                    },
                    "required": [
                      "mode",
                      "source",
                      "grab",
                      "from",
                      "to"
                    ],
                    "type": "object"
                  },
                  "walk": {
                    "additionalProperties": false,
                    "properties": {
                      "stage": {
                        "enum": [
                          "stage1_session_hybrid",
                          "stage2_precise_hamming"
                        ],
                        "type": "string"
                      },
                      "stoppedEarly": {
                        "type": "boolean"
                      }
                    },
                    "required": [
                      "stage",
                      "stoppedEarly"
                    ],
                    "type": "object"
                  }
                },
                "required": [],
                "type": "object"
              },
              "results": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "bestSpan": {
                      "type": "string"
                    },
                    "distilled": {
                      "type": "string"
                    },
                    "eventTime": {
                      "type": "string"
                    },
                    "id": {
                      "type": "string"
                    },
                    "representation": {
                      "const": "distilled"
                    },
                    "retrievalSource": {
                      "enum": [
                        "anchor",
                        "walk",
                        "both",
                        "hit",
                        "fact",
                        "fact-match",
                        "tunnel"
                      ],
                      "type": "string"
                    },
                    "room": {
                      "type": "string"
                    },
                    "score": {
                      "type": "number"
                    },
                    "sscFacts": {
                      "type": "string"
                    },
                    "subject": {
                      "type": "string"
                    },
                    "tier": {
                      "enum": [
                        "summary",
                        "original"
                      ],
                      "type": "string"
                    }
                  },
                  "required": [
                    "id",
                    "eventTime"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "results"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_recall_connected"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Recall compact distilled memory projections.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "recall_distilled",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "compression": {
            "enum": [
              "deterministic",
              "learned_preferred",
              "learned_required"
            ],
            "type": "string"
          },
          "compression_work_limit": {
            "default": 16384,
            "description": "Maximum input words examined by learned compression; model context limits also apply.",
            "maximum": 16384,
            "minimum": 1,
            "type": "integer"
          },
          "echo_query": {
            "type": "boolean"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "filter": {
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "preservation": {
            "enum": [
              "bounded",
              "complete_source_on_failure"
            ],
            "type": "string"
          },
          "query": {
            "type": "string"
          },
          "target_tokens": {
            "minimum": 1,
            "type": "integer"
          },
          "wing": {
            "type": "string"
          }
        },
        "required": [
          "query"
        ],
        "type": "object"
      },
      "intents": [
        "Recall compact distilled memory projections."
      ],
      "lens_lane_order": 10,
      "name": "moot_recall_distilled",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "capabilities": {
                "additionalProperties": false,
                "properties": {
                  "compression": {
                    "items": {
                      "additionalProperties": false,
                      "properties": {
                        "actualTokens": {
                          "minimum": 0,
                          "type": "integer"
                        },
                        "attribution": {
                          "type": "string"
                        },
                        "providerIdentity": {
                          "type": "string"
                        },
                        "reason": {
                          "type": "string"
                        },
                        "requestedTokens": {
                          "minimum": 0,
                          "type": "integer"
                        },
                        "retainedSpans": {
                          "items": {
                            "additionalProperties": false,
                            "properties": {
                              "endScalar": {
                                "minimum": 0,
                                "type": "integer"
                              },
                              "endUTF8Byte": {
                                "minimum": 0,
                                "type": "integer"
                              },
                              "startScalar": {
                                "minimum": 0,
                                "type": "integer"
                              },
                              "startUTF8Byte": {
                                "minimum": 0,
                                "type": "integer"
                              }
                            },
                            "required": [
                              "startScalar",
                              "endScalar",
                              "startUTF8Byte",
                              "endUTF8Byte"
                            ],
                            "type": "object"
                          },
                          "type": "array"
                        },
                        "sourceID": {
                          "type": "string"
                        },
                        "sourceRevision": {
                          "type": "string"
                        },
                        "status": {
                          "type": "string"
                        },
                        "strategyApplied": {
                          "type": "string"
                        },
                        "tokenizerBudgetID": {
                          "type": "string"
                        }
                      },
                      "required": [
                        "sourceID",
                        "sourceRevision",
                        "attribution",
                        "status",
                        "strategyApplied",
                        "tokenizerBudgetID",
                        "requestedTokens",
                        "actualTokens",
                        "retainedSpans"
                      ],
                      "type": "object"
                    },
                    "type": "array"
                  },
                  "discrimination": {
                    "enum": [
                      "low",
                      "medium"
                    ],
                    "type": "string"
                  },
                  "distillation": {
                    "additionalProperties": false,
                    "properties": {
                      "display": {
                        "type": "string"
                      },
                      "estimated": {
                        "type": "boolean"
                      },
                      "estimator": {
                        "type": "string"
                      },
                      "originalTokens": {
                        "minimum": 0,
                        "type": "integer"
                      },
                      "returnedTokens": {
                        "minimum": 0,
                        "type": "integer"
                      },
                      "savedPercent": {
                        "type": "integer"
                      },
                      "savedTokens": {
                        "type": "integer"
                      },
                      "skim": {
                        "additionalProperties": false,
                        "properties": {
                          "omittedTokens": {
                            "minimum": 0,
                            "type": "integer"
                          }
                        },
                        "required": [
                          "omittedTokens"
                        ],
                        "type": "object"
                      }
                    },
                    "required": [
                      "returnedTokens",
                      "originalTokens",
                      "savedTokens",
                      "savedPercent",
                      "estimated",
                      "estimator",
                      "display"
                    ],
                    "type": "object"
                  }
                },
                "required": [
                  "distillation"
                ],
                "type": "object"
              },
              "results": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "bestSpan": {
                      "type": "string"
                    },
                    "distilled": {
                      "type": "string"
                    },
                    "eventTime": {
                      "type": "string"
                    },
                    "id": {
                      "type": "string"
                    },
                    "representation": {
                      "const": "distilled"
                    },
                    "retrievalSource": {
                      "enum": [
                        "anchor",
                        "walk",
                        "both",
                        "hit",
                        "fact",
                        "fact-match",
                        "tunnel"
                      ],
                      "type": "string"
                    },
                    "room": {
                      "type": "string"
                    },
                    "score": {
                      "type": "number"
                    },
                    "sscFacts": {
                      "type": "string"
                    },
                    "subject": {
                      "type": "string"
                    },
                    "tier": {
                      "enum": [
                        "summary",
                        "original"
                      ],
                      "type": "string"
                    }
                  },
                  "required": [
                    "id",
                    "eventTime"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "results",
              "capabilities"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_recall_distilled"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Set the server's recall effort: how many candidates the cross-encoder re-ranker takes, how many it scores, and how deep the keyword lane reaches (low 50 / 30 and 64, medium 100 / 60 and 128, high 150 / 100 and 256, ultra 512 / 300 and 512). Saves the level for every later recall on this server and reports it read back. A frozen server refuses it.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "recall_effort_set",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "effort": {
            "enum": [
              "low",
              "medium",
              "high",
              "ultra"
            ],
            "type": "string"
          }
        },
        "required": [
          "effort"
        ],
        "type": "object"
      },
      "intents": [
        "set recall effort",
        "rerank depth"
      ],
      "name": "moot_recall_effort_set",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "origin": {
                "enum": [
                  "setting",
                  "default"
                ],
                "type": "string"
              },
              "persisted": {
                "enum": [
                  "low",
                  "medium",
                  "high",
                  "ultra",
                  "refused"
                ],
                "type": "string"
              }
            },
            "required": [
              "origin"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_recall_effort_set"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Show the server's recall effort in force (low, medium, high or ultra; unset means low) and, when the estate's preferences hold another level, that level, which the server takes at its next start.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "recall_effort_status",
      "input_schema": {
        "additionalProperties": false,
        "properties": {},
        "type": "object"
      },
      "intents": [
        "show recall effort",
        "recall effort status"
      ],
      "name": "moot_recall_effort_status",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "effort": {
                "enum": [
                  "low",
                  "medium",
                  "high",
                  "ultra"
                ],
                "type": "string"
              },
              "origin": {
                "enum": [
                  "setting",
                  "default"
                ],
                "type": "string"
              },
              "persisted": {
                "enum": [
                  "low",
                  "medium",
                  "high",
                  "ultra",
                  "refused"
                ],
                "type": "string"
              }
            },
            "required": [
              "effort",
              "origin"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_recall_effort_status"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Recall known-token answers with a named precision composition.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "recall_precise",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "composition": {
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "filter": {
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "pool": {
            "maximum": 500,
            "minimum": 1,
            "type": "integer"
          },
          "query": {
            "type": "string"
          },
          "wing": {
            "type": "string"
          }
        },
        "required": [
          "query"
        ],
        "type": "object"
      },
      "intents": [
        "Recall known-token answers with a named precision composition."
      ],
      "lens_lane_order": 3,
      "name": "moot_recall_precise",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "capabilities": {
                "additionalProperties": false,
                "properties": {
                  "discrimination": {
                    "enum": [
                      "low",
                      "medium"
                    ],
                    "type": "string"
                  },
                  "temporal": {
                    "additionalProperties": false,
                    "properties": {
                      "from": {
                        "type": "string"
                      },
                      "grab": {
                        "enum": [
                          "pool",
                          "dated"
                        ],
                        "type": "string"
                      },
                      "mode": {
                        "enum": [
                          "loose",
                          "tight"
                        ],
                        "type": "string"
                      },
                      "source": {
                        "type": "string"
                      },
                      "to": {
                        "type": "string"
                      },
                      "widenedDays": {
                        "type": "integer"
                      }
                    },
                    "required": [
                      "mode",
                      "source",
                      "grab",
                      "from",
                      "to"
                    ],
                    "type": "object"
                  },
                  "walk": {
                    "additionalProperties": false,
                    "properties": {
                      "stage": {
                        "enum": [
                          "stage1_session_hybrid",
                          "stage2_precise_hamming"
                        ],
                        "type": "string"
                      },
                      "stoppedEarly": {
                        "type": "boolean"
                      }
                    },
                    "required": [
                      "stage",
                      "stoppedEarly"
                    ],
                    "type": "object"
                  }
                },
                "required": [],
                "type": "object"
              },
              "results": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "bestSpan": {
                      "type": "string"
                    },
                    "distilled": {
                      "type": "string"
                    },
                    "eventTime": {
                      "type": "string"
                    },
                    "id": {
                      "type": "string"
                    },
                    "representation": {
                      "const": "distilled"
                    },
                    "retrievalSource": {
                      "enum": [
                        "anchor",
                        "walk",
                        "both",
                        "hit",
                        "fact",
                        "fact-match",
                        "tunnel"
                      ],
                      "type": "string"
                    },
                    "room": {
                      "type": "string"
                    },
                    "score": {
                      "type": "number"
                    },
                    "sscFacts": {
                      "type": "string"
                    },
                    "subject": {
                      "type": "string"
                    },
                    "tier": {
                      "enum": [
                        "summary",
                        "original"
                      ],
                      "type": "string"
                    }
                  },
                  "required": [
                    "id",
                    "eventTime"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "results"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_recall_precise"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Recall inside a neighbourhood named by a cue: an ordinary search for `cue` (a short lead such as a person, place or thing) takes its top hits; the facts nearest the cue, by fact vector and by keyword, add the memories they came from; the memories whose text states one of those facts join as fact matches, even when they share no word with the cue; and every memory a tunnel links to a hit or a fact's source joins too. That set is the scope, and the full `query` is then searched inside it alone, with the same lexical and span ranking every search uses. A row must belong to the cue's neighbourhood and answer the question; each row says whether it entered the scope as a cue hit, as the source of a fact, as a memory stating a fact, or through a tunnel. `wing` confines both stages.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "recall_scoped",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "cue": {
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "filter": {
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "query": {
            "type": "string"
          },
          "wing": {
            "type": "string"
          }
        },
        "required": [
          "cue",
          "query"
        ],
        "type": "object"
      },
      "intents": [
        "Search a question inside the memories a cue names, the memories its facts came from or are stated in, and the memories tunnelled to them."
      ],
      "lens_lane_order": 7,
      "name": "moot_recall_scoped",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "capabilities": {
                "additionalProperties": false,
                "properties": {
                  "discrimination": {
                    "enum": [
                      "low",
                      "medium"
                    ],
                    "type": "string"
                  },
                  "temporal": {
                    "additionalProperties": false,
                    "properties": {
                      "from": {
                        "type": "string"
                      },
                      "grab": {
                        "enum": [
                          "pool",
                          "dated"
                        ],
                        "type": "string"
                      },
                      "mode": {
                        "enum": [
                          "loose",
                          "tight"
                        ],
                        "type": "string"
                      },
                      "source": {
                        "type": "string"
                      },
                      "to": {
                        "type": "string"
                      },
                      "widenedDays": {
                        "type": "integer"
                      }
                    },
                    "required": [
                      "mode",
                      "source",
                      "grab",
                      "from",
                      "to"
                    ],
                    "type": "object"
                  },
                  "walk": {
                    "additionalProperties": false,
                    "properties": {
                      "stage": {
                        "enum": [
                          "stage1_session_hybrid",
                          "stage2_precise_hamming"
                        ],
                        "type": "string"
                      },
                      "stoppedEarly": {
                        "type": "boolean"
                      }
                    },
                    "required": [
                      "stage",
                      "stoppedEarly"
                    ],
                    "type": "object"
                  }
                },
                "required": [],
                "type": "object"
              },
              "results": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "bestSpan": {
                      "type": "string"
                    },
                    "distilled": {
                      "type": "string"
                    },
                    "eventTime": {
                      "type": "string"
                    },
                    "id": {
                      "type": "string"
                    },
                    "representation": {
                      "const": "distilled"
                    },
                    "retrievalSource": {
                      "enum": [
                        "anchor",
                        "walk",
                        "both",
                        "hit",
                        "fact",
                        "fact-match",
                        "tunnel"
                      ],
                      "type": "string"
                    },
                    "room": {
                      "type": "string"
                    },
                    "score": {
                      "type": "number"
                    },
                    "sscFacts": {
                      "type": "string"
                    },
                    "subject": {
                      "type": "string"
                    },
                    "tier": {
                      "enum": [
                        "summary",
                        "original"
                      ],
                      "type": "string"
                    }
                  },
                  "required": [
                    "id",
                    "eventTime"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "results"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_recall_scoped"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Recall memories with a named composition, or independently query a stored signal using signal plus mode only. `room` (a room name) narrows the recall to that room of `wing` and requires `wing`, since room names repeat across wings.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "recall_shaped",
      "input_schema": {
        "additionalProperties": false,
        "oneOf": [
          {
            "not": {
              "anyOf": [
                {
                  "required": [
                    "signal"
                  ]
                },
                {
                  "required": [
                    "mode"
                  ]
                }
              ]
            }
          },
          {
            "not": {
              "required": [
                "preset"
              ]
            },
            "properties": {
              "frontier_k": {
                "maximum": 256,
                "minimum": 1,
                "type": "integer"
              },
              "limit": {
                "maximum": 256,
                "minimum": 1,
                "type": "integer"
              },
              "query": {
                "minLength": 1,
                "pattern": "\\S",
                "type": "string"
              }
            },
            "required": [
              "signal",
              "mode"
            ]
          }
        ],
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "expand": {
            "enum": [
              "lexicon"
            ],
            "type": "string"
          },
          "filter": {
            "type": "string"
          },
          "frontier_k": {
            "minimum": 1,
            "type": "integer"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "mode": {
            "enum": [
              "only"
            ],
            "type": "string"
          },
          "preset": {
            "type": "string"
          },
          "query": {
            "type": "string"
          },
          "room": {
            "type": "string"
          },
          "room_id": {
            "format": "uuid",
            "type": "string"
          },
          "signal": {
            "additionalProperties": false,
            "properties": {
              "kind": {
                "enum": [
                  "dense",
                  "centroid",
                  "topic",
                  "lexicon"
                ],
                "type": "string"
              },
              "model": {
                "minLength": 1,
                "pattern": "\\S",
                "type": "string"
              },
              "scope": {
                "oneOf": [
                  {
                    "additionalProperties": false,
                    "properties": {
                      "estate": {
                        "const": true
                      }
                    },
                    "required": [
                      "estate"
                    ],
                    "type": "object"
                  },
                  {
                    "additionalProperties": false,
                    "properties": {
                      "wing": {
                        "minLength": 1,
                        "pattern": "\\S",
                        "type": "string"
                      }
                    },
                    "required": [
                      "wing"
                    ],
                    "type": "object"
                  },
                  {
                    "additionalProperties": false,
                    "properties": {
                      "room": {
                        "minLength": 1,
                        "pattern": "\\S",
                        "type": "string"
                      }
                    },
                    "required": [
                      "room"
                    ],
                    "type": "object"
                  }
                ]
              }
            },
            "required": [
              "kind",
              "model",
              "scope"
            ],
            "type": "object"
          },
          "wing": {
            "type": "string"
          },
          "wing_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [
          "query"
        ],
        "type": "object"
      },
      "intents": [
        "Recall memories with the selected shaped-retrieval composition.",
        "Query one stored signal independently."
      ],
      "lens_lane_order": 5,
      "name": "moot_recall_shaped",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "oneOf": [
              {
                "additionalProperties": false,
                "properties": {
                  "capabilities": {
                    "additionalProperties": false,
                    "properties": {
                      "discrimination": {
                        "enum": [
                          "low",
                          "medium"
                        ],
                        "type": "string"
                      },
                      "routing": {
                        "additionalProperties": false,
                        "properties": {
                          "fallback": {
                            "enum": [
                              "none",
                              "balanced"
                            ],
                            "type": "string"
                          },
                          "preset": {
                            "enum": [
                              "routed",
                              "topic_routed",
                              "lexicon_expanded"
                            ],
                            "type": "string"
                          },
                          "readReceipt": {
                            "additionalProperties": false,
                            "properties": {
                              "actualBudget": {
                                "minimum": 0,
                                "type": "integer"
                              },
                              "appliedSignal": {
                                "additionalProperties": false,
                                "properties": {
                                  "kind": {
                                    "enum": [
                                      "dense",
                                      "centroid",
                                      "topic",
                                      "lexicon"
                                    ],
                                    "type": "string"
                                  },
                                  "model": {
                                    "minLength": 1,
                                    "pattern": "\\S",
                                    "type": "string"
                                  },
                                  "scope": {
                                    "oneOf": [
                                      {
                                        "additionalProperties": false,
                                        "properties": {
                                          "estate": {
                                            "const": true
                                          }
                                        },
                                        "required": [
                                          "estate"
                                        ],
                                        "type": "object"
                                      },
                                      {
                                        "additionalProperties": false,
                                        "properties": {
                                          "wing": {
                                            "minLength": 1,
                                            "pattern": "\\S",
                                            "type": "string"
                                          }
                                        },
                                        "required": [
                                          "wing"
                                        ],
                                        "type": "object"
                                      },
                                      {
                                        "additionalProperties": false,
                                        "properties": {
                                          "room": {
                                            "minLength": 1,
                                            "pattern": "\\S",
                                            "type": "string"
                                          }
                                        },
                                        "required": [
                                          "room"
                                        ],
                                        "type": "object"
                                      }
                                    ]
                                  }
                                },
                                "required": [
                                  "kind",
                                  "model",
                                  "scope"
                                ],
                                "type": "object"
                              },
                              "availability": {
                                "enum": [
                                  "available",
                                  "missing",
                                  "dirty",
                                  "unsupported",
                                  "blocked"
                                ],
                                "type": "string"
                              },
                              "candidateOrigin": {
                                "enum": [
                                  "selected_signal"
                                ],
                                "type": "string"
                              },
                              "coverage": {
                                "additionalProperties": false,
                                "properties": {
                                  "complete": {
                                    "type": "boolean"
                                  },
                                  "eligible": {
                                    "minimum": 0,
                                    "type": "integer"
                                  },
                                  "indexed": {
                                    "minimum": 0,
                                    "type": "integer"
                                  },
                                  "returned": {
                                    "minimum": 0,
                                    "type": "integer"
                                  }
                                },
                                "required": [
                                  "returned"
                                ],
                                "type": "object"
                              },
                              "elapsedMilliseconds": {
                                "type": "number"
                              },
                              "fallback": {
                                "enum": [
                                  "none"
                                ],
                                "type": "string"
                              },
                              "generation": {
                                "type": "string"
                              },
                              "reason": {
                                "type": "string"
                              },
                              "representation": {
                                "type": "string"
                              },
                              "requestedSignal": {
                                "additionalProperties": false,
                                "properties": {
                                  "kind": {
                                    "enum": [
                                      "dense",
                                      "centroid",
                                      "topic",
                                      "lexicon"
                                    ],
                                    "type": "string"
                                  },
                                  "model": {
                                    "minLength": 1,
                                    "pattern": "\\S",
                                    "type": "string"
                                  },
                                  "scope": {
                                    "oneOf": [
                                      {
                                        "additionalProperties": false,
                                        "properties": {
                                          "estate": {
                                            "const": true
                                          }
                                        },
                                        "required": [
                                          "estate"
                                        ],
                                        "type": "object"
                                      },
                                      {
                                        "additionalProperties": false,
                                        "properties": {
                                          "wing": {
                                            "minLength": 1,
                                            "pattern": "\\S",
                                            "type": "string"
                                          }
                                        },
                                        "required": [
                                          "wing"
                                        ],
                                        "type": "object"
                                      },
                                      {
                                        "additionalProperties": false,
                                        "properties": {
                                          "room": {
                                            "minLength": 1,
                                            "pattern": "\\S",
                                            "type": "string"
                                          }
                                        },
                                        "required": [
                                          "room"
                                        ],
                                        "type": "object"
                                      }
                                    ]
                                  }
                                },
                                "required": [
                                  "kind",
                                  "model",
                                  "scope"
                                ],
                                "type": "object"
                              },
                              "resolvedModelID": {
                                "type": "string"
                              },
                              "scope": {
                                "oneOf": [
                                  {
                                    "additionalProperties": false,
                                    "properties": {
                                      "estate": {
                                        "const": true
                                      }
                                    },
                                    "required": [
                                      "estate"
                                    ],
                                    "type": "object"
                                  },
                                  {
                                    "additionalProperties": false,
                                    "properties": {
                                      "wing": {
                                        "minLength": 1,
                                        "pattern": "\\S",
                                        "type": "string"
                                      }
                                    },
                                    "required": [
                                      "wing"
                                    ],
                                    "type": "object"
                                  },
                                  {
                                    "additionalProperties": false,
                                    "properties": {
                                      "room": {
                                        "minLength": 1,
                                        "pattern": "\\S",
                                        "type": "string"
                                      }
                                    },
                                    "required": [
                                      "room"
                                    ],
                                    "type": "object"
                                  }
                                ]
                              },
                              "scopeGenerations": {
                                "additionalProperties": {
                                  "type": "string"
                                },
                                "type": "object"
                              }
                            },
                            "required": [
                              "actualBudget",
                              "availability",
                              "candidateOrigin",
                              "coverage",
                              "elapsedMilliseconds",
                              "fallback",
                              "requestedSignal",
                              "scope"
                            ],
                            "type": "object"
                          },
                          "status": {
                            "enum": [
                              "applied",
                              "unavailable"
                            ],
                            "type": "string"
                          }
                        },
                        "required": [
                          "preset",
                          "status",
                          "fallback"
                        ],
                        "type": "object"
                      },
                      "temporal": {
                        "additionalProperties": false,
                        "properties": {
                          "from": {
                            "type": "string"
                          },
                          "grab": {
                            "enum": [
                              "pool",
                              "dated"
                            ],
                            "type": "string"
                          },
                          "mode": {
                            "enum": [
                              "loose",
                              "tight"
                            ],
                            "type": "string"
                          },
                          "source": {
                            "type": "string"
                          },
                          "to": {
                            "type": "string"
                          },
                          "widenedDays": {
                            "type": "integer"
                          }
                        },
                        "required": [
                          "mode",
                          "source",
                          "grab",
                          "from",
                          "to"
                        ],
                        "type": "object"
                      },
                      "walk": {
                        "additionalProperties": false,
                        "properties": {
                          "stage": {
                            "enum": [
                              "stage1_session_hybrid",
                              "stage2_precise_hamming"
                            ],
                            "type": "string"
                          },
                          "stoppedEarly": {
                            "type": "boolean"
                          }
                        },
                        "required": [
                          "stage",
                          "stoppedEarly"
                        ],
                        "type": "object"
                      }
                    },
                    "required": [],
                    "type": "object"
                  },
                  "results": {
                    "items": {
                      "additionalProperties": false,
                      "properties": {
                        "bestSpan": {
                          "type": "string"
                        },
                        "distilled": {
                          "type": "string"
                        },
                        "eventTime": {
                          "type": "string"
                        },
                        "id": {
                          "type": "string"
                        },
                        "representation": {
                          "const": "distilled"
                        },
                        "retrievalSource": {
                          "enum": [
                            "anchor",
                            "walk",
                            "both",
                            "hit",
                            "fact",
                            "fact-match",
                            "tunnel"
                          ],
                          "type": "string"
                        },
                        "room": {
                          "type": "string"
                        },
                        "score": {
                          "type": "number"
                        },
                        "sscFacts": {
                          "type": "string"
                        },
                        "subject": {
                          "type": "string"
                        },
                        "tier": {
                          "enum": [
                            "summary",
                            "original"
                          ],
                          "type": "string"
                        }
                      },
                      "required": [
                        "id",
                        "eventTime"
                      ],
                      "type": "object"
                    },
                    "type": "array"
                  }
                },
                "required": [
                  "results"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "items": {
                    "items": {
                      "oneOf": [
                        {
                          "additionalProperties": false,
                          "properties": {
                            "bestSpan": {
                              "type": "string"
                            },
                            "distilled": {
                              "type": "string"
                            },
                            "eventTime": {
                              "type": "string"
                            },
                            "id": {
                              "type": "string"
                            },
                            "representation": {
                              "const": "distilled"
                            },
                            "retrievalSource": {
                              "enum": [
                                "anchor",
                                "walk",
                                "both",
                                "hit",
                                "fact",
                                "fact-match",
                                "tunnel"
                              ],
                              "type": "string"
                            },
                            "room": {
                              "type": "string"
                            },
                            "score": {
                              "type": "number"
                            },
                            "sscFacts": {
                              "type": "string"
                            },
                            "subject": {
                              "type": "string"
                            },
                            "tier": {
                              "enum": [
                                "summary",
                                "original"
                              ],
                              "type": "string"
                            }
                          },
                          "required": [
                            "id",
                            "eventTime"
                          ],
                          "type": "object"
                        },
                        {
                          "additionalProperties": false,
                          "properties": {
                            "evidence": {
                              "items": {
                                "additionalProperties": false,
                                "properties": {
                                  "bestSpan": {
                                    "type": "string"
                                  },
                                  "distilled": {
                                    "type": "string"
                                  },
                                  "eventTime": {
                                    "type": "string"
                                  },
                                  "id": {
                                    "type": "string"
                                  },
                                  "representation": {
                                    "const": "distilled"
                                  },
                                  "retrievalSource": {
                                    "enum": [
                                      "anchor",
                                      "walk",
                                      "both",
                                      "hit",
                                      "fact",
                                      "fact-match",
                                      "tunnel"
                                    ],
                                    "type": "string"
                                  },
                                  "room": {
                                    "type": "string"
                                  },
                                  "score": {
                                    "type": "number"
                                  },
                                  "sscFacts": {
                                    "type": "string"
                                  },
                                  "subject": {
                                    "type": "string"
                                  },
                                  "tier": {
                                    "enum": [
                                      "summary",
                                      "original"
                                    ],
                                    "type": "string"
                                  }
                                },
                                "required": [
                                  "id",
                                  "eventTime"
                                ],
                                "type": "object"
                              },
                              "type": "array"
                            },
                            "id": {
                              "type": "string"
                            },
                            "label": {
                              "type": "string"
                            },
                            "scopeID": {
                              "type": "string"
                            },
                            "score": {
                              "type": "number"
                            },
                            "topic": {
                              "additionalProperties": false,
                              "properties": {
                                "labels": {
                                  "items": {
                                    "type": "string"
                                  },
                                  "type": "array"
                                },
                                "memberSourceIDs": {
                                  "items": {
                                    "type": "string"
                                  },
                                  "type": "array"
                                },
                                "topicSpace": {
                                  "type": "string"
                                }
                              },
                              "required": [
                                "labels",
                                "memberSourceIDs",
                                "topicSpace"
                              ],
                              "type": "object"
                            }
                          },
                          "required": [
                            "id",
                            "label",
                            "scopeID",
                            "score",
                            "evidence"
                          ],
                          "type": "object"
                        },
                        {
                          "additionalProperties": false,
                          "properties": {
                            "id": {
                              "type": "string"
                            },
                            "score": {
                              "type": "number"
                            },
                            "term": {
                              "type": "string"
                            },
                            "wingID": {
                              "type": "string"
                            }
                          },
                          "required": [
                            "id",
                            "score",
                            "term",
                            "wingID"
                          ],
                          "type": "object"
                        }
                      ]
                    },
                    "type": "array"
                  },
                  "readReceipt": {
                    "additionalProperties": false,
                    "properties": {
                      "actualBudget": {
                        "minimum": 0,
                        "type": "integer"
                      },
                      "appliedSignal": {
                        "additionalProperties": false,
                        "properties": {
                          "kind": {
                            "enum": [
                              "dense",
                              "centroid",
                              "topic",
                              "lexicon"
                            ],
                            "type": "string"
                          },
                          "model": {
                            "minLength": 1,
                            "pattern": "\\S",
                            "type": "string"
                          },
                          "scope": {
                            "oneOf": [
                              {
                                "additionalProperties": false,
                                "properties": {
                                  "estate": {
                                    "const": true
                                  }
                                },
                                "required": [
                                  "estate"
                                ],
                                "type": "object"
                              },
                              {
                                "additionalProperties": false,
                                "properties": {
                                  "wing": {
                                    "minLength": 1,
                                    "pattern": "\\S",
                                    "type": "string"
                                  }
                                },
                                "required": [
                                  "wing"
                                ],
                                "type": "object"
                              },
                              {
                                "additionalProperties": false,
                                "properties": {
                                  "room": {
                                    "minLength": 1,
                                    "pattern": "\\S",
                                    "type": "string"
                                  }
                                },
                                "required": [
                                  "room"
                                ],
                                "type": "object"
                              }
                            ]
                          }
                        },
                        "required": [
                          "kind",
                          "model",
                          "scope"
                        ],
                        "type": "object"
                      },
                      "availability": {
                        "enum": [
                          "available",
                          "missing",
                          "dirty",
                          "unsupported",
                          "blocked"
                        ],
                        "type": "string"
                      },
                      "candidateOrigin": {
                        "enum": [
                          "selected_signal"
                        ],
                        "type": "string"
                      },
                      "coverage": {
                        "additionalProperties": false,
                        "properties": {
                          "complete": {
                            "type": "boolean"
                          },
                          "eligible": {
                            "minimum": 0,
                            "type": "integer"
                          },
                          "indexed": {
                            "minimum": 0,
                            "type": "integer"
                          },
                          "returned": {
                            "minimum": 0,
                            "type": "integer"
                          }
                        },
                        "required": [
                          "returned"
                        ],
                        "type": "object"
                      },
                      "elapsedMilliseconds": {
                        "type": "number"
                      },
                      "fallback": {
                        "enum": [
                          "none"
                        ],
                        "type": "string"
                      },
                      "generation": {
                        "type": "string"
                      },
                      "reason": {
                        "type": "string"
                      },
                      "representation": {
                        "type": "string"
                      },
                      "requestedSignal": {
                        "additionalProperties": false,
                        "properties": {
                          "kind": {
                            "enum": [
                              "dense",
                              "centroid",
                              "topic",
                              "lexicon"
                            ],
                            "type": "string"
                          },
                          "model": {
                            "minLength": 1,
                            "pattern": "\\S",
                            "type": "string"
                          },
                          "scope": {
                            "oneOf": [
                              {
                                "additionalProperties": false,
                                "properties": {
                                  "estate": {
                                    "const": true
                                  }
                                },
                                "required": [
                                  "estate"
                                ],
                                "type": "object"
                              },
                              {
                                "additionalProperties": false,
                                "properties": {
                                  "wing": {
                                    "minLength": 1,
                                    "pattern": "\\S",
                                    "type": "string"
                                  }
                                },
                                "required": [
                                  "wing"
                                ],
                                "type": "object"
                              },
                              {
                                "additionalProperties": false,
                                "properties": {
                                  "room": {
                                    "minLength": 1,
                                    "pattern": "\\S",
                                    "type": "string"
                                  }
                                },
                                "required": [
                                  "room"
                                ],
                                "type": "object"
                              }
                            ]
                          }
                        },
                        "required": [
                          "kind",
                          "model",
                          "scope"
                        ],
                        "type": "object"
                      },
                      "resolvedModelID": {
                        "type": "string"
                      },
                      "scope": {
                        "oneOf": [
                          {
                            "additionalProperties": false,
                            "properties": {
                              "estate": {
                                "const": true
                              }
                            },
                            "required": [
                              "estate"
                            ],
                            "type": "object"
                          },
                          {
                            "additionalProperties": false,
                            "properties": {
                              "wing": {
                                "minLength": 1,
                                "pattern": "\\S",
                                "type": "string"
                              }
                            },
                            "required": [
                              "wing"
                            ],
                            "type": "object"
                          },
                          {
                            "additionalProperties": false,
                            "properties": {
                              "room": {
                                "minLength": 1,
                                "pattern": "\\S",
                                "type": "string"
                              }
                            },
                            "required": [
                              "room"
                            ],
                            "type": "object"
                          }
                        ]
                      },
                      "scopeGenerations": {
                        "additionalProperties": {
                          "type": "string"
                        },
                        "type": "object"
                      }
                    },
                    "required": [
                      "actualBudget",
                      "availability",
                      "candidateOrigin",
                      "coverage",
                      "elapsedMilliseconds",
                      "fallback",
                      "requestedSignal",
                      "scope"
                    ],
                    "type": "object"
                  },
                  "resultKind": {
                    "enum": [
                      "sources",
                      "containers",
                      "terms"
                    ],
                    "type": "string"
                  }
                },
                "required": [
                  "items",
                  "readReceipt",
                  "resultKind"
                ],
                "type": "object"
              }
            ]
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_recall_shaped"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Find memories that mean the same as the question even when they share no words with it.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "similar_recall",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "default": 10,
            "maximum": 50,
            "minimum": 1,
            "type": "integer"
          },
          "query": {
            "minLength": 1,
            "type": "string"
          }
        },
        "required": [
          "query"
        ],
        "type": "object"
      },
      "intents": [
        "similar memories",
        "paraphrase recall",
        "meaning search"
      ],
      "name": "moot_recall_similar",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "matches": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "event_time": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "excerpt": {
                      "type": "string"
                    },
                    "fetch": {
                      "additionalProperties": false,
                      "properties": {
                        "arguments": {
                          "additionalProperties": false,
                          "properties": {
                            "memory_id": {
                              "format": "uuid",
                              "type": "string"
                            }
                          },
                          "required": [
                            "memory_id"
                          ],
                          "type": "object"
                        },
                        "tool": {
                          "const": "moot_memory_get"
                        }
                      },
                      "required": [
                        "tool",
                        "arguments"
                      ],
                      "type": "object"
                    },
                    "memory_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "room": {
                      "type": "string"
                    },
                    "score": {
                      "type": "number"
                    }
                  },
                  "required": [
                    "memory_id",
                    "room",
                    "excerpt",
                    "score",
                    "fetch"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "matches"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_recall_similar"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Recall memories using an explicit or parsed temporal window.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "recall_temporal",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "filter": {
            "type": "string"
          },
          "from": {
            "type": "string"
          },
          "grab": {
            "enum": [
              "pool",
              "dated"
            ],
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "pool": {
            "maximum": 500,
            "minimum": 1,
            "type": "integer"
          },
          "query": {
            "type": "string"
          },
          "to": {
            "type": "string"
          },
          "window": {
            "enum": [
              "loose",
              "tight"
            ],
            "type": "string"
          },
          "wing": {
            "type": "string"
          }
        },
        "required": [
          "query"
        ],
        "type": "object"
      },
      "intents": [
        "Recall memories using an explicit or parsed temporal window."
      ],
      "lens_lane_order": 4,
      "name": "moot_recall_temporal",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "capabilities": {
                "additionalProperties": false,
                "properties": {
                  "discrimination": {
                    "enum": [
                      "low",
                      "medium"
                    ],
                    "type": "string"
                  },
                  "temporal": {
                    "additionalProperties": false,
                    "properties": {
                      "from": {
                        "type": "string"
                      },
                      "grab": {
                        "enum": [
                          "pool",
                          "dated"
                        ],
                        "type": "string"
                      },
                      "mode": {
                        "enum": [
                          "loose",
                          "tight"
                        ],
                        "type": "string"
                      },
                      "source": {
                        "type": "string"
                      },
                      "to": {
                        "type": "string"
                      },
                      "widenedDays": {
                        "type": "integer"
                      }
                    },
                    "required": [
                      "mode",
                      "source",
                      "grab",
                      "from",
                      "to"
                    ],
                    "type": "object"
                  },
                  "walk": {
                    "additionalProperties": false,
                    "properties": {
                      "stage": {
                        "enum": [
                          "stage1_session_hybrid",
                          "stage2_precise_hamming"
                        ],
                        "type": "string"
                      },
                      "stoppedEarly": {
                        "type": "boolean"
                      }
                    },
                    "required": [
                      "stage",
                      "stoppedEarly"
                    ],
                    "type": "object"
                  }
                },
                "required": [],
                "type": "object"
              },
              "results": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "bestSpan": {
                      "type": "string"
                    },
                    "distilled": {
                      "type": "string"
                    },
                    "eventTime": {
                      "type": "string"
                    },
                    "id": {
                      "type": "string"
                    },
                    "representation": {
                      "const": "distilled"
                    },
                    "retrievalSource": {
                      "enum": [
                        "anchor",
                        "walk",
                        "both",
                        "hit",
                        "fact",
                        "fact-match",
                        "tunnel"
                      ],
                      "type": "string"
                    },
                    "room": {
                      "type": "string"
                    },
                    "score": {
                      "type": "number"
                    },
                    "sscFacts": {
                      "type": "string"
                    },
                    "subject": {
                      "type": "string"
                    },
                    "tier": {
                      "enum": [
                        "summary",
                        "original"
                      ],
                      "type": "string"
                    }
                  },
                  "required": [
                    "id",
                    "eventTime"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "results"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_recall_temporal"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Recall memories from a vague cue.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "recall_vague",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "echo_query": {
            "type": "boolean"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "filter": {
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "query": {
            "type": "string"
          },
          "wing": {
            "type": "string"
          }
        },
        "required": [
          "query"
        ],
        "type": "object"
      },
      "intents": [
        "Recall memories from a vague cue."
      ],
      "lens_lane_order": 11,
      "name": "moot_recall_vague",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "capabilities": {
                "additionalProperties": false,
                "properties": {
                  "discrimination": {
                    "enum": [
                      "low",
                      "medium"
                    ],
                    "type": "string"
                  },
                  "temporal": {
                    "additionalProperties": false,
                    "properties": {
                      "from": {
                        "type": "string"
                      },
                      "grab": {
                        "enum": [
                          "pool",
                          "dated"
                        ],
                        "type": "string"
                      },
                      "mode": {
                        "enum": [
                          "loose",
                          "tight"
                        ],
                        "type": "string"
                      },
                      "source": {
                        "type": "string"
                      },
                      "to": {
                        "type": "string"
                      },
                      "widenedDays": {
                        "type": "integer"
                      }
                    },
                    "required": [
                      "mode",
                      "source",
                      "grab",
                      "from",
                      "to"
                    ],
                    "type": "object"
                  },
                  "walk": {
                    "additionalProperties": false,
                    "properties": {
                      "stage": {
                        "enum": [
                          "stage1_session_hybrid",
                          "stage2_precise_hamming"
                        ],
                        "type": "string"
                      },
                      "stoppedEarly": {
                        "type": "boolean"
                      }
                    },
                    "required": [
                      "stage",
                      "stoppedEarly"
                    ],
                    "type": "object"
                  }
                },
                "required": [],
                "type": "object"
              },
              "results": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "bestSpan": {
                      "type": "string"
                    },
                    "distilled": {
                      "type": "string"
                    },
                    "eventTime": {
                      "type": "string"
                    },
                    "id": {
                      "type": "string"
                    },
                    "representation": {
                      "const": "distilled"
                    },
                    "retrievalSource": {
                      "enum": [
                        "anchor",
                        "walk",
                        "both",
                        "hit",
                        "fact",
                        "fact-match",
                        "tunnel"
                      ],
                      "type": "string"
                    },
                    "room": {
                      "type": "string"
                    },
                    "score": {
                      "type": "number"
                    },
                    "sscFacts": {
                      "type": "string"
                    },
                    "subject": {
                      "type": "string"
                    },
                    "tier": {
                      "enum": [
                        "summary",
                        "original"
                      ],
                      "type": "string"
                    }
                  },
                  "required": [
                    "id",
                    "eventTime"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "results"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_recall_vague"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Recall with the bounded escalation ladder.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "recall_walk",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "echo_query": {
            "type": "boolean"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "filter": {
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "query": {
            "type": "string"
          },
          "wing": {
            "type": "string"
          }
        },
        "required": [
          "query"
        ],
        "type": "object"
      },
      "intents": [
        "Recall with the bounded escalation ladder."
      ],
      "lens_lane_order": 13,
      "name": "moot_recall_walk",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "capabilities": {
                "additionalProperties": false,
                "properties": {
                  "discrimination": {
                    "enum": [
                      "low",
                      "medium"
                    ],
                    "type": "string"
                  },
                  "temporal": {
                    "additionalProperties": false,
                    "properties": {
                      "from": {
                        "type": "string"
                      },
                      "grab": {
                        "enum": [
                          "pool",
                          "dated"
                        ],
                        "type": "string"
                      },
                      "mode": {
                        "enum": [
                          "loose",
                          "tight"
                        ],
                        "type": "string"
                      },
                      "source": {
                        "type": "string"
                      },
                      "to": {
                        "type": "string"
                      },
                      "widenedDays": {
                        "type": "integer"
                      }
                    },
                    "required": [
                      "mode",
                      "source",
                      "grab",
                      "from",
                      "to"
                    ],
                    "type": "object"
                  },
                  "walk": {
                    "additionalProperties": false,
                    "properties": {
                      "stage": {
                        "enum": [
                          "stage1_session_hybrid",
                          "stage2_precise_hamming"
                        ],
                        "type": "string"
                      },
                      "stoppedEarly": {
                        "type": "boolean"
                      }
                    },
                    "required": [
                      "stage",
                      "stoppedEarly"
                    ],
                    "type": "object"
                  }
                },
                "required": [],
                "type": "object"
              },
              "results": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "bestSpan": {
                      "type": "string"
                    },
                    "distilled": {
                      "type": "string"
                    },
                    "eventTime": {
                      "type": "string"
                    },
                    "id": {
                      "type": "string"
                    },
                    "representation": {
                      "const": "distilled"
                    },
                    "retrievalSource": {
                      "enum": [
                        "anchor",
                        "walk",
                        "both",
                        "hit",
                        "fact",
                        "fact-match",
                        "tunnel"
                      ],
                      "type": "string"
                    },
                    "room": {
                      "type": "string"
                    },
                    "score": {
                      "type": "number"
                    },
                    "sscFacts": {
                      "type": "string"
                    },
                    "subject": {
                      "type": "string"
                    },
                    "tier": {
                      "enum": [
                        "summary",
                        "original"
                      ],
                      "type": "string"
                    }
                  },
                  "required": [
                    "id",
                    "eventTime"
                  ],
                  "type": "object"
                },
                "type": "array"
              }
            },
            "required": [
              "results"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_recall_walk"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Reclassify stored field-density categories.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "reclassify_fdc",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "apply": {
            "type": "boolean"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "limit": {
            "maximum": 50000,
            "minimum": 1,
            "type": "integer"
          },
          "mode": {
            "enum": [
              "suspectOnly",
              "all",
              "scorer"
            ],
            "type": "string"
          },
          "selections": {
            "items": {
              "additionalProperties": false,
              "properties": {
                "result_id": {
                  "minLength": 1,
                  "type": "string"
                },
                "source_id": {
                  "minLength": 1,
                  "type": "string"
                },
                "source_revision_digest": {
                  "minLength": 1,
                  "type": "string"
                }
              },
              "required": [
                "source_id",
                "result_id",
                "source_revision_digest"
              ],
              "type": "object"
            },
            "maxItems": 25,
            "type": "array"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [
        "Reclassify stored field-density categories."
      ],
      "name": "moot_reclassify_fdc",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "candidates": {
                "minimum": 0,
                "type": "integer"
              },
              "changes": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "id": {
                      "minLength": 1,
                      "type": "string"
                    },
                    "new_code": {
                      "minLength": 1,
                      "type": "string"
                    },
                    "new_qid": {
                      "type": "string"
                    },
                    "old_code": {
                      "minLength": 1,
                      "type": "string"
                    },
                    "old_qid": {
                      "type": "string"
                    },
                    "package_id": {
                      "minLength": 1,
                      "type": "string"
                    },
                    "policy_profile_id": {
                      "minLength": 1,
                      "type": "string"
                    },
                    "raw_score": {
                      "maximum": 1,
                      "minimum": 0,
                      "type": "number"
                    },
                    "result_id": {
                      "minLength": 1,
                      "type": "string"
                    },
                    "source_revision_digest": {
                      "minLength": 1,
                      "type": "string"
                    }
                  },
                  "required": [
                    "id",
                    "old_code",
                    "new_code"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "changes_omitted": {
                "minimum": 0,
                "type": "integer"
              },
              "empty_content": {
                "minimum": 0,
                "type": "integer"
              },
              "estate_recalced_data_version_after": {
                "type": "string"
              },
              "estate_recalced_data_version_before": {
                "type": "string"
              },
              "fdc_data_version": {
                "minLength": 1,
                "type": "string"
              },
              "fdc_recalculation_version": {
                "minLength": 1,
                "type": "string"
              },
              "floor_stamp": {
                "type": "string"
              },
              "mode": {
                "enum": [
                  "suspectOnly",
                  "all",
                  "scorer"
                ],
                "type": "string"
              },
              "scanned": {
                "minimum": 0,
                "type": "integer"
              },
              "skipped_non_candidate_changes": {
                "minimum": 0,
                "type": "integer"
              },
              "unchanged": {
                "minimum": 0,
                "type": "integer"
              },
              "unclassified_after": {
                "minimum": 0,
                "type": "integer"
              },
              "updated": {
                "minimum": 0,
                "type": "integer"
              },
              "would_update": {
                "minimum": 0,
                "type": "integer"
              }
            },
            "required": [
              "fdc_data_version",
              "fdc_recalculation_version",
              "scanned",
              "unchanged",
              "empty_content",
              "candidates",
              "updated",
              "would_update",
              "unclassified_after",
              "skipped_non_candidate_changes",
              "floor_stamp",
              "changes",
              "changes_omitted"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_reclassify_fdc"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Rebuild dense wing indexes and optional lexicons for an authorized wing or estate.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "reindex",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "lanes": {
            "enum": [
              "all",
              "dense"
            ],
            "type": "string"
          },
          "scope": {
            "enum": [
              "estate",
              "wing"
            ],
            "type": "string"
          },
          "wing_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [
        "Rebuild dense wing indexes and optional lexicons for an authorized wing or estate."
      ],
      "name": "moot_reindex",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "maintenance": {
                "additionalProperties": false,
                "properties": {
                  "completed": {
                    "type": "boolean"
                  },
                  "failure": {
                    "type": "string"
                  },
                  "lanes": {
                    "enum": [
                      "all",
                      "dense"
                    ],
                    "type": "string"
                  },
                  "lexicon_wing_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "lexicon_wings": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "lsa_lane": {
                    "enum": [
                      "disabled"
                    ],
                    "type": "string"
                  },
                  "owed_signal_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "owed_signals": {
                    "items": {
                      "additionalProperties": false,
                      "properties": {
                        "lane": {
                          "enum": [
                            "lsa",
                            "lexicon",
                            "topics"
                          ],
                          "type": "string"
                        },
                        "reason": {
                          "type": "string"
                        },
                        "scope_id": {
                          "type": "string"
                        }
                      },
                      "required": [
                        "lane",
                        "reason",
                        "scope_id"
                      ],
                      "type": "object"
                    },
                    "type": "array"
                  },
                  "owed_topic_room_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "owed_topic_rooms": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "rebuilt_wing_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "rebuilt_wings": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "scope": {
                    "enum": [
                      "estate",
                      "wing",
                      "import"
                    ],
                    "type": "string"
                  },
                  "topic_room_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "topic_rooms": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  },
                  "topics": {
                    "enum": [
                      "cycle",
                      "now"
                    ],
                    "type": "string"
                  },
                  "touched_wing_count": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "touched_wings": {
                    "items": {
                      "type": "string"
                    },
                    "type": "array"
                  }
                },
                "required": [
                  "completed",
                  "lexicon_wing_count",
                  "lexicon_wings",
                  "owed_topic_room_count",
                  "owed_topic_rooms",
                  "rebuilt_wing_count",
                  "rebuilt_wings",
                  "topic_room_count",
                  "topic_rooms",
                  "topics",
                  "touched_wing_count",
                  "touched_wings"
                ],
                "type": "object"
              },
              "state": {
                "enum": [
                  "running",
                  "already_running",
                  "completed",
                  "incomplete"
                ],
                "type": "string"
              }
            },
            "required": [
              "state"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_reindex"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Retire one fact with an explicit reason.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "retire_fact",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "fact_id": {
            "format": "uuid",
            "type": "string"
          },
          "reason": {
            "type": "string"
          }
        },
        "required": [
          "fact_id"
        ],
        "type": "object"
      },
      "intents": [
        "Retire one fact with an explicit reason."
      ],
      "name": "moot_retire_fact",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {},
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_retire_fact"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Accept or decline one provisional extracted fact.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "review_fact",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "decision": {
            "enum": [
              "accept",
              "decline"
            ],
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "fact_id": {
            "format": "uuid",
            "type": "string"
          },
          "note": {
            "type": "string"
          }
        },
        "required": [
          "fact_id",
          "decision"
        ],
        "type": "object"
      },
      "intents": [
        "Accept or decline one provisional extracted fact."
      ],
      "name": "moot_review_fact",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {},
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_review_fact"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Review a proposed connection and record its settled lifecycle.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "review_tunnel",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "decision": {
            "enum": [
              "accept",
              "endorse",
              "reject"
            ],
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "note": {
            "type": "string"
          },
          "tunnel_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [
          "tunnel_id",
          "decision"
        ],
        "type": "object"
      },
      "intents": [
        "review a proposed connection and record its settled lifecycle"
      ],
      "name": "moot_review_tunnel",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "oneOf": [
              {
                "additionalProperties": false,
                "properties": {
                  "contested": {
                    "type": "boolean"
                  },
                  "distinct_endorsers": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "new_endorser": {
                    "type": "boolean"
                  }
                },
                "required": [
                  "new_endorser",
                  "distinct_endorsers",
                  "contested"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {
                  "contested": {
                    "type": "boolean"
                  },
                  "withdrawn": {
                    "type": "boolean"
                  }
                },
                "required": [
                  "withdrawn",
                  "contested"
                ],
                "type": "object"
              },
              {
                "additionalProperties": false,
                "properties": {},
                "type": "object"
              }
            ]
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_review_tunnel"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Produce a grounded synthesis from authorized memories.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "synthesize",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "filter": {
            "description": "Filter kind: unconfirmed, userConfirmed, exportable, contained, hasLinks. 'hasLinks' scopes synthesis to drawers with links/citations. Composable with query. null is invalid.",
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "query": {
            "type": "string"
          },
          "wing": {
            "description": "Scope the candidate pool to one wing by name; absent means the whole estate. Composable with query and filter.",
            "type": "string"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [
        "Produce a grounded synthesis from authorized memories."
      ],
      "lens_lane_order": 2,
      "name": "moot_synthesize",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "cues": {
                "items": {
                  "type": "string"
                },
                "type": "array"
              },
              "results": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "context": {
                      "type": "string"
                    },
                    "event_time": {
                      "format": "date-time",
                      "type": "string"
                    },
                    "excerpt": {
                      "maxLength": 512,
                      "type": "string"
                    },
                    "fetch": {
                      "additionalProperties": false,
                      "properties": {
                        "arguments": {
                          "additionalProperties": false,
                          "properties": {
                            "memory_id": {
                              "format": "uuid",
                              "type": "string"
                            }
                          },
                          "required": [
                            "memory_id"
                          ],
                          "type": "object"
                        },
                        "tool": {
                          "const": "moot_memory_get"
                        }
                      },
                      "required": [
                        "tool",
                        "arguments"
                      ],
                      "type": "object"
                    },
                    "memory_id": {
                      "format": "uuid",
                      "type": "string"
                    },
                    "provenance": {
                      "type": "string"
                    },
                    "score": {
                      "type": "number"
                    },
                    "subject": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "memory_id",
                    "event_time",
                    "fetch"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "summary": {
                "type": "string"
              }
            },
            "required": [
              "summary",
              "results"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_synthesize"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Read the current timing report.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "timing_report",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "type": "object"
      },
      "intents": [
        "timing report",
        "performance timing"
      ],
      "name": "moot_timing_report",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "since_ms": {
                "const": 0
              },
              "truncated": {
                "type": "boolean"
              },
              "watermark_ms": {
                "type": "integer"
              }
            },
            "required": [
              "since_ms",
              "truncated",
              "watermark_ms"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_timing_report"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": []
    },
    {
      "description": "Change an explicit mutable field of one memory.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "update_memory",
      "input_schema": {
        "additionalProperties": false,
        "allOf": [
          {
            "else": {
              "not": {
                "required": [
                  "subject"
                ]
              }
            },
            "if": {
              "properties": {
                "mutation": {
                  "const": "set_subject"
                }
              },
              "required": [
                "mutation"
              ]
            },
            "then": {
              "required": [
                "subject"
              ]
            }
          },
          {
            "else": {
              "not": {
                "required": [
                  "sensitivity"
                ]
              }
            },
            "if": {
              "properties": {
                "mutation": {
                  "const": "correct_sensitivity"
                }
              },
              "required": [
                "mutation"
              ]
            },
            "then": {
              "required": [
                "sensitivity"
              ]
            }
          },
          {
            "else": {
              "not": {
                "required": [
                  "exportability"
                ]
              }
            },
            "if": {
              "properties": {
                "mutation": {
                  "const": "correct_exportability"
                }
              },
              "required": [
                "mutation"
              ]
            },
            "then": {
              "required": [
                "exportability"
              ]
            }
          },
          {
            "if": {
              "properties": {
                "mutation": {
                  "const": "confirm"
                }
              },
              "required": [
                "mutation"
              ]
            },
            "then": {
              "not": {
                "required": [
                  "note"
                ]
              }
            }
          }
        ],
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "exportability": {
            "enum": [
              "private",
              "public"
            ],
            "type": "string"
          },
          "memory_id": {
            "format": "uuid",
            "type": "string"
          },
          "mutation": {
            "enum": [
              "confirm",
              "reject",
              "contest",
              "resolve",
              "supersede",
              "revive",
              "accept",
              "set_subject",
              "correct_sensitivity",
              "correct_exportability"
            ],
            "type": "string"
          },
          "note": {
            "type": "string"
          },
          "sensitivity": {
            "enum": [
              "normal",
              "elevated",
              "restricted",
              "secret"
            ],
            "type": "string"
          },
          "subject": {
            "maxLength": 120,
            "minLength": 1,
            "type": "string"
          }
        },
        "required": [
          "memory_id",
          "mutation"
        ],
        "type": "object"
      },
      "intents": [
        "change an explicit mutable field of one memory"
      ],
      "name": "moot_update_memory",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {},
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_update_memory"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Export the authorized selected estate scope to a local vault.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "vault_export",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "scope": {
            "type": "string"
          },
          "vaultPath": {
            "type": "string"
          }
        },
        "required": [
          "vaultPath"
        ],
        "type": "object"
      },
      "intents": [
        "Export the authorized selected estate scope to a local vault."
      ],
      "name": "moot_vault_export",
      "open_world": true,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "job_id": {
                "format": "uuid",
                "type": "string"
              },
              "scope": {
                "type": "string"
              },
              "status": {
                "enum": [
                  "running",
                  "complete"
                ],
                "type": "string"
              }
            },
            "required": [
              "job_id",
              "status"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_vault_export"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": [
        "vault"
      ]
    },
    {
      "description": "Import a local vault into the selected estate.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "vault_import",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "mode": {
            "type": "string"
          },
          "vaultPath": {
            "type": "string"
          }
        },
        "required": [
          "vaultPath"
        ],
        "type": "object"
      },
      "intents": [
        "Import a local vault into the selected estate."
      ],
      "name": "moot_vault_import",
      "open_world": true,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "job_id": {
                "format": "uuid",
                "type": "string"
              },
              "note_count": {
                "minimum": 0,
                "type": "integer"
              },
              "status": {
                "enum": [
                  "running",
                  "complete"
                ],
                "type": "string"
              }
            },
            "required": [
              "job_id",
              "status",
              "note_count"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_vault_import"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": [
        "vault"
      ]
    },
    {
      "description": "Fetch the status of one vault job. Returns running, complete, or failed status with progress details.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "vault_job",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "job_id": {
            "description": "Job ID returned by moot_vault_import or moot_vault_export.",
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [
          "job_id"
        ],
        "type": "object"
      },
      "intents": [
        "Fetch the status of one vault job."
      ],
      "name": "moot_vault_job",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "drawers_skipped_tombstoned": {
                "minimum": 0,
                "type": "integer"
              },
              "drawers_skipped_unchanged": {
                "minimum": 0,
                "type": "integer"
              },
              "drawers_updated": {
                "minimum": 0,
                "type": "integer"
              },
              "drawers_written": {
                "minimum": 0,
                "type": "integer"
              },
              "elapsed_ms": {
                "minimum": 0,
                "type": "integer"
              },
              "error": {
                "type": "string"
              },
              "exported_at": {
                "format": "date-time",
                "type": "string"
              },
              "fdc_classified": {
                "minimum": 0,
                "type": "integer"
              },
              "fdc_unclassified": {
                "minimum": 0,
                "type": "integer"
              },
              "items_skipped": {
                "minimum": 0,
                "type": "integer"
              },
              "job_id": {
                "format": "uuid",
                "type": "string"
              },
              "kind": {
                "enum": [
                  "export",
                  "import"
                ],
                "type": "string"
              },
              "note_count": {
                "minimum": 0,
                "type": "integer"
              },
              "progress": {
                "additionalProperties": false,
                "properties": {
                  "processed": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "total": {
                    "minimum": 0,
                    "type": "integer"
                  }
                },
                "required": [
                  "processed",
                  "total"
                ],
                "type": "object"
              },
              "status": {
                "enum": [
                  "running",
                  "complete",
                  "failed"
                ],
                "type": "string"
              },
              "tunnels_created": {
                "minimum": 0,
                "type": "integer"
              },
              "vault_path": {
                "type": "string"
              }
            },
            "required": [
              "job_id",
              "kind",
              "vault_path",
              "elapsed_ms",
              "status"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_vault_job"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": [
        "vault"
      ]
    },
    {
      "description": "Compare a local vault with the estate and optionally apply reconciliation.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "vault_reconcile",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "apply": {
            "type": "boolean"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "vaultPath": {
            "type": "string"
          }
        },
        "required": [
          "vaultPath"
        ],
        "type": "object"
      },
      "intents": [
        "Compare a local vault with the estate and optionally apply reconciliation."
      ],
      "name": "moot_vault_reconcile",
      "open_world": true,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "added": {
                "items": {
                  "type": "string"
                },
                "type": "array"
              },
              "candidate_count": {
                "minimum": 0,
                "type": "integer"
              },
              "candidates": {
                "items": {
                  "additionalProperties": false,
                  "properties": {
                    "sha256": {
                      "type": "string"
                    },
                    "stable_source_key": {
                      "type": "string"
                    },
                    "vault_path": {
                      "type": "string"
                    }
                  },
                  "required": [
                    "stable_source_key",
                    "vault_path",
                    "sha256"
                  ],
                  "type": "object"
                },
                "type": "array"
              },
              "deleted": {
                "items": {
                  "type": "string"
                },
                "type": "array"
              },
              "import_report": {
                "additionalProperties": false,
                "properties": {
                  "drawers_skipped_tombstoned": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "drawers_skipped_unchanged": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "drawers_updated": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "drawers_written": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "fdc_classified": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "fdc_unclassified": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "items_skipped": {
                    "minimum": 0,
                    "type": "integer"
                  },
                  "tunnels_created": {
                    "minimum": 0,
                    "type": "integer"
                  }
                },
                "required": [
                  "drawers_written",
                  "drawers_updated",
                  "items_skipped",
                  "tunnels_created",
                  "fdc_classified",
                  "fdc_unclassified",
                  "drawers_skipped_unchanged",
                  "drawers_skipped_tombstoned"
                ],
                "type": "object"
              },
              "import_set_count": {
                "minimum": 0,
                "type": "integer"
              },
              "missing": {
                "items": {
                  "type": "string"
                },
                "type": "array"
              },
              "missing_count": {
                "minimum": 0,
                "type": "integer"
              },
              "modified": {
                "items": {
                  "type": "string"
                },
                "type": "array"
              }
            },
            "required": [
              "added",
              "modified",
              "deleted",
              "missing",
              "import_set_count",
              "candidate_count",
              "missing_count"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_vault_reconcile"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": [
        "vault"
      ]
    },
    {
      "description": "Inspect local vault synchronization state.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "vault_status",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "vaultPath": {
            "type": "string"
          }
        },
        "required": [
          "vaultPath"
        ],
        "type": "object"
      },
      "intents": [
        "Inspect local vault synchronization state."
      ],
      "name": "moot_vault_status",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "last_export": {
                "format": "date-time",
                "type": "string"
              },
              "manifest_present": {
                "type": "boolean"
              },
              "note_count": {
                "minimum": 0,
                "type": "integer"
              },
              "path": {
                "type": "string"
              }
            },
            "required": [
              "manifest_present",
              "path"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "read"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_vault_status"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": true,
      "requires": [
        "vault"
      ]
    },
    {
      "description": "Withdraw one memory from ordinary recall while retaining audit history.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "withdraw_memory",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "memory_id": {
            "format": "uuid",
            "type": "string"
          },
          "reason": {
            "type": "string"
          }
        },
        "required": [
          "memory_id"
        ],
        "type": "object"
      },
      "intents": [
        "withdraw one memory from ordinary recall while retaining audit history"
      ],
      "name": "moot_withdraw_memory",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {},
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_withdraw_memory"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    },
    {
      "description": "Write one durable journal entry.",
      "destructive": false,
      "effect": "write",
      "example": null,
      "identity": "write_journal",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "content": {
            "type": "string"
          },
          "entry_time": {
            "type": "string"
          },
          "estate_id": {
            "format": "uuid",
            "type": "string"
          },
          "tags": {
            "type": "string"
          }
        },
        "required": [
          "content"
        ],
        "type": "object"
      },
      "intents": [
        "Write one durable journal entry."
      ],
      "name": "moot_write_journal",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": false,
            "properties": {
              "agent_name": {
                "type": "string"
              },
              "written_at": {
                "format": "date-time",
                "type": "string"
              }
            },
            "required": [
              "agent_name"
            ],
            "type": "object"
          },
          "hint": {
            "type": "string"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "completeness": {
                "const": "incomplete"
              },
              "effect": {
                "const": "write"
              }
            },
            "required": [
              "completeness",
              "effect"
            ],
            "type": "object"
          },
          "surface_version": {
            "const": "v2"
          },
          "tool": {
            "const": "moot_write_journal"
          }
        },
        "required": [
          "surface_version",
          "tool",
          "data",
          "meta"
        ],
        "type": "object"
      },
      "provenance": "interface",
      "read_only": false,
      "requires": []
    }
  ]
}

"""##
}
