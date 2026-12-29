extension AriaCatalog {
    static let firstPartyJSON = #"""
{
  "admitted_older": [
    {
      "capability_digest": "7c463881e3522eb5c6a5f9265b94508def5585c5b3060a092e95bc083ef06e06",
      "contract_version": "1.2.0"
    },
    {
      "capability_digest": "3cb6f168d86fc2c1dc0f5384f1ac5972c8c16d49ff08b32a862abaaab2d3a77e",
      "contract_version": "1.1.0"
    },
    {
      "capability_digest": "88d682d7dd74754040b9a6ae5c81c9ddabcb830ee1fc0d0891e573edbebbfde7",
      "contract_version": "1.0.0"
    }
  ],
  "aria_supported_version": "v2",
  "capabilities": [
    "memory.capture",
    "memory.read",
    "memory.mutate",
    "memory.connect",
    "connection.read",
    "fact.capture",
    "fact.read",
    "fact.review",
    "fact.retire",
    "journal.read",
    "recall.precise",
    "cognition.review",
    "estate.inspect"
  ],
  "contract_version": "1.3.0",
  "operations": [
    {
      "description": "Mark one authorized memory as user-confirmed.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "first_party_memory_confirm",
      "input_schema": {
        "additionalProperties": false,
        "oneOf": [
          {
            "not": {
              "required": [
                "memory_id"
              ]
            },
            "required": [
              "id"
            ]
          },
          {
            "not": {
              "required": [
                "id"
              ]
            },
            "required": [
              "memory_id"
            ]
          }
        ],
        "properties": {
          "id": {
            "format": "uuid",
            "type": "string"
          },
          "memory_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_confirm_memory",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "write"
              }
            },
            "required": [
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
      "description": "List authorized proposed connections awaiting review.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_connection_proposals",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "limit": {
            "minimum": 1,
            "type": "integer"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_connection_proposals",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Inspect selected-estate background drain progress.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_drain_status",
      "input_schema": {
        "additionalProperties": false,
        "properties": {},
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_drain_status",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Permanently erase one memory after explicit confirmation.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "first_party_memory_erase",
      "input_schema": {
        "additionalProperties": false,
        "allOf": [
          {
            "oneOf": [
              {
                "not": {
                  "required": [
                    "memory_id"
                  ]
                },
                "required": [
                  "id"
                ]
              },
              {
                "not": {
                  "required": [
                    "id"
                  ]
                },
                "required": [
                  "memory_id"
                ]
              }
            ]
          },
          {
            "oneOf": [
              {
                "not": {
                  "required": [
                    "confirmation"
                  ]
                },
                "required": [
                  "confirmed"
                ]
              },
              {
                "not": {
                  "required": [
                    "confirmed"
                  ]
                },
                "required": [
                  "confirmation"
                ]
              }
            ]
          }
        ],
        "properties": {
          "confirmation": {
            "const": true,
            "type": "boolean"
          },
          "confirmed": {
            "const": true,
            "type": "boolean"
          },
          "id": {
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
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_erase_memory",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "write"
              }
            },
            "required": [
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
      "description": "Inspect selected-estate status and effective surface metadata.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_estate_status",
      "input_schema": {
        "additionalProperties": false,
        "properties": {},
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_estate_status",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Search authorized facts by text or typed fact fields.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_fact_search",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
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
          "object": {
            "type": "string"
          },
          "predicate": {
            "type": "string"
          },
          "query": {
            "type": "string"
          },
          "source_id_exact": {
            "type": "string"
          },
          "subject": {
            "type": "string"
          },
          "subject_exact": {
            "type": "string"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_fact_search",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Store a typed fact, optionally grounded in a source memory.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "first_party_fact_capture",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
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
      "intents": [],
      "name": "moot_file_fact",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "write"
              }
            },
            "required": [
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
      "description": "Capture a durable memory in the authenticated caller's selected estate.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "first_party_memory_capture",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "content": {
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
      "intents": [],
      "name": "moot_file_memory",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "write"
              }
            },
            "required": [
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
      "description": "Find authorized low-cohesion memories or dataset anomalies.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_lens_cohesion",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "dataset_id": {
            "format": "uuid",
            "type": "string"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_lens_cohesion",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Surface authorized recorded contradictions and proposed findings.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_lens_contradiction",
      "input_schema": {
        "additionalProperties": false,
        "properties": {},
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_lens_contradiction",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Measure authorized distribution drift across a temporal split.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_lens_drift",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "splitAt": {
            "type": "string"
          }
        },
        "required": [
          "splitAt"
        ],
        "type": "object"
      },
      "intents": [],
      "name": "moot_lens_drift",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Identify authorized memory hubs by graph centrality.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_lens_keystones",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "keystoneOnly": {
            "type": "boolean"
          },
          "topK": {
            "minimum": 1,
            "type": "integer"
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
      "intents": [],
      "name": "moot_lens_keystones",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Measure temporal momentum for authorized themes.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_lens_theme_weather",
      "input_schema": {
        "additionalProperties": false,
        "properties": {},
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_lens_theme_weather",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Create a directed typed connection between two authorized memories.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "first_party_memory_link",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "confidence": {
            "type": "string"
          },
          "evidence": {
            "type": "string"
          },
          "from_id": {
            "format": "uuid",
            "type": "string"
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
      "intents": [],
      "name": "moot_link_memories",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "write"
              }
            },
            "required": [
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
      "description": "List callable cognition lenses available to the authenticated provider.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_lenses",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "verbose": {
            "type": "boolean"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_list_lenses",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Read one authorized memory from the authenticated caller's selected estate.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_memory_read",
      "input_schema": {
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
      "intents": [],
      "name": "moot_memory_get",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "List authorized memory structure in the authenticated caller's selected estate.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_memory_list",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "cursor": {
            "minLength": 1,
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
      "intents": [],
      "name": "moot_memory_list",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Search authorized memories in the authenticated caller's selected estate.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_memory_search",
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
          "filter": {
            "enum": [
              "exportable"
            ],
            "type": "string"
          },
          "limit": {
            "minimum": 1,
            "type": "integer"
          },
          "near": {
            "format": "uuid",
            "type": "string"
          },
          "query": {
            "type": "string"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_memory_search",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Move one authorized memory to a location, retaining its current wing when wing is omitted.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "first_party_memory_move",
      "input_schema": {
        "additionalProperties": false,
        "allOf": [
          {
            "oneOf": [
              {
                "not": {
                  "required": [
                    "memory_id"
                  ]
                },
                "required": [
                  "id"
                ]
              },
              {
                "not": {
                  "required": [
                    "id"
                  ]
                },
                "required": [
                  "memory_id"
                ]
              }
            ]
          },
          {
            "oneOf": [
              {
                "not": {
                  "required": [
                    "room"
                  ]
                },
                "required": [
                  "location"
                ]
              },
              {
                "not": {
                  "required": [
                    "location"
                  ]
                },
                "required": [
                  "room"
                ]
              }
            ]
          }
        ],
        "properties": {
          "id": {
            "format": "uuid",
            "type": "string"
          },
          "location": {
            "minLength": 1,
            "type": "string"
          },
          "memory_id": {
            "format": "uuid",
            "type": "string"
          },
          "room": {
            "minLength": 1,
            "type": "string"
          },
          "wing": {
            "minLength": 1,
            "type": "string"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_move_memory",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "write"
              }
            },
            "required": [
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
      "description": "Read authorized journal entries in recorded order.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_journal_read",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "after": {
            "type": "string"
          },
          "before": {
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
      "intents": [],
      "name": "moot_read_journal",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Inspect selected-estate derived-state rebuild progress.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_rebuild_status",
      "input_schema": {
        "additionalProperties": false,
        "properties": {},
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_rebuild_status",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Recall authorized memories with the typed precision composition.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_recall_precise",
      "input_schema": {
        "additionalProperties": false,
        "properties": {
          "filter": {
            "enum": [
              "exportable"
            ],
            "type": "string"
          },
          "limit": {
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
      "intents": [],
      "name": "moot_recall_precise",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Retire one fact with an explicit reason.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "first_party_fact_retire",
      "input_schema": {
        "additionalProperties": false,
        "oneOf": [
          {
            "not": {
              "required": [
                "fact_id"
              ]
            },
            "required": [
              "id"
            ]
          },
          {
            "not": {
              "required": [
                "id"
              ]
            },
            "required": [
              "fact_id"
            ]
          }
        ],
        "properties": {
          "fact_id": {
            "format": "uuid",
            "type": "string"
          },
          "id": {
            "format": "uuid",
            "type": "string"
          },
          "reason": {
            "type": "string"
          }
        },
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_retire_fact",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "write"
              }
            },
            "required": [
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
      "identity": "first_party_fact_review",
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
      "intents": [],
      "name": "moot_review_fact",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "write"
              }
            },
            "required": [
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
      "identity": "first_party_tunnel_review",
      "input_schema": {
        "additionalProperties": false,
        "oneOf": [
          {
            "not": {
              "required": [
                "decision"
              ]
            },
            "required": [
              "verdict"
            ]
          },
          {
            "not": {
              "required": [
                "verdict"
              ]
            },
            "required": [
              "decision"
            ]
          }
        ],
        "properties": {
          "decision": {
            "enum": [
              "accept",
              "endorse",
              "reject"
            ],
            "type": "string"
          },
          "note": {
            "type": "string"
          },
          "tunnel_id": {
            "format": "uuid",
            "type": "string"
          },
          "verdict": {
            "enum": [
              "accept",
              "endorse",
              "reject"
            ],
            "type": "string"
          }
        },
        "required": [
          "tunnel_id"
        ],
        "type": "object"
      },
      "intents": [],
      "name": "moot_review_tunnel",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "write"
              }
            },
            "required": [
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
      "description": "Inspect selected-estate operation timing diagnostics.",
      "destructive": false,
      "effect": "read",
      "example": null,
      "identity": "first_party_timing_report",
      "input_schema": {
        "additionalProperties": false,
        "properties": {},
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_timing_report",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "read"
              }
            },
            "required": [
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
      "description": "Change one explicit mutable field of an authorized memory.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "first_party_memory_update",
      "input_schema": {
        "additionalProperties": false,
        "oneOf": [
          {
            "not": {
              "required": [
                "memory_id"
              ]
            },
            "required": [
              "id"
            ]
          },
          {
            "not": {
              "required": [
                "id"
              ]
            },
            "required": [
              "memory_id"
            ]
          }
        ],
        "properties": {
          "exportability": {
            "enum": [
              "private",
              "public"
            ],
            "type": "string"
          },
          "id": {
            "format": "uuid",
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
          "mutation"
        ],
        "type": "object"
      },
      "intents": [],
      "name": "moot_update_memory",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "write"
              }
            },
            "required": [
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
      "description": "Withdraw one memory from ordinary recall while retaining its audit history.",
      "destructive": true,
      "effect": "write",
      "example": null,
      "identity": "first_party_memory_withdraw",
      "input_schema": {
        "additionalProperties": false,
        "oneOf": [
          {
            "not": {
              "required": [
                "memory_id"
              ]
            },
            "required": [
              "id"
            ]
          },
          {
            "not": {
              "required": [
                "id"
              ]
            },
            "required": [
              "memory_id"
            ]
          }
        ],
        "properties": {
          "id": {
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
        "required": [],
        "type": "object"
      },
      "intents": [],
      "name": "moot_withdraw_memory",
      "open_world": false,
      "output_schema": {
        "additionalProperties": false,
        "properties": {
          "data": {
            "additionalProperties": true,
            "type": "object"
          },
          "meta": {
            "additionalProperties": true,
            "properties": {
              "effect": {
                "const": "write"
              }
            },
            "required": [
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
    }
  ],
  "provider_name": "FirstPartyProvider"
}

"""#
}
