import Foundation
import FactExtractionKit

/// The template meanings Jev's state carries (`template meaning` =
/// `<template>: <meaning>`), exactly as the lab's evaluation set gave them
/// (`judge/decider/eval.jsonl` in the model lab's runs folder, absent from the lab;
/// one meaning per template, 38 templates). A template without one (today
/// `birthday`) is not sent: its candidates go to the local judge. Rust twin:
/// `JEV_TEMPLATE_MEANINGS`.
public enum JevTemplateMeanings {
    /// The meanings by template name.
    public static let meanings: [String: String] = [
        "age": "the stated age of a person in years",
        "assignment": "who owns or is assigned to an item, task or role",
        "assistant_info": "the assistant tells the user something specific about the user or their own situation",
        "attribute": "an attribute value of a thing, system or record",
        "characteristic": "a person's trait, skill, identity, value or lasting condition",
        "commitment": "a person's future plan, intention or goal",
        "configuration": "a setting value or version of a system",
        "confirmation": "a booking, order or payment confirmation with its reference, item or amount",
        "contact": "a phone, email, address or handle of a person or organisation",
        "correction": "a correction of something stated earlier",
        "decision": "a settled or explicitly open decision, approval or rejection",
        "education": "a person's school, degree or field of study",
        "event": "a completed personal event or experience",
        "health": "a person's health condition",
        "identifier": "an identifier, code or location of a thing or record",
        "issue": "a problem, bug or incident with a thing or system",
        "item_state": "the state or state change of a work item, order or record, or a check result",
        "marital_status": "whether a person is married, single, engaged, divorced or widowed",
        "metric": "a measured value or count of something",
        "name_link": "two names that refer to the same thing",
        "occupation": "a person's job, role or employer",
        "origin": "where a person comes from or grew up",
        "physical": "a physical attribute of a person with its value",
        "possession": "something a person owns or has, including pets",
        "preference": "an explicit like, dislike or favourite, including tools, process and output style",
        "procedure": "the steps or standing process for doing a task",
        "project_status": "where a project, workstream or plan step stands, or its planned next step",
        "purchase": "something bought, with buyer, price or seller",
        "rationale": "the reason given for a decision, rule or design choice",
        "relationship": "the tie between a person and another specific person",
        "residence": "where a person lives",
        "routine": "a habitual or recurring activity of a person",
        "rule_policy": "a binding rule, policy or limit",
        "schedule": "an appointment or deadline with a stated time",
        "terms": "a quote, contract, renewal or amount owed",
        "tool_behavior": "how a named tool, system, command or model behaves, returns or fails when used",
        "work_event": "an action a person or agent took on the work, such as a fix, run, change or mistake",
        "work_location": "where a person works",
    ]
}
