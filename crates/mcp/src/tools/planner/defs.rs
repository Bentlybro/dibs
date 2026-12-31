use serde_json::{Value, json};

use super::super::tool;

fn fields() -> Value {
    json!({
        "title": { "type": "string", "description": "Short and specific, starting with a verb." },
        "background": { "type": "string", "description": "What this worker should know from before, and nothing about other jobs: where things stand now, what the person already decided, what was tried and did not work, what to keep off. Go back through the whole chat for it. A card in Todo needs this; if there is truly nothing, say so in a few words." },
        "said": { "type": "array", "items": { "type": "string" }, "description": "The person's own words this card comes from, copied exactly, mistakes included. One entry per passage. Take in everything they said about it, also remarks that count for all cards. Empty only when the card isn't from something they said." },
        "guides": { "type": "array", "items": { "type": "string" }, "description": "Full paths of the docs the worker must read for this card. Only the ones that matter to it." },
        "body": { "type": "string", "description": "The job in your clear words: everything a worker needs who has never seen this chat: the goal, relevant files, decisions already made, and what is out of scope." },
        "done_when": { "type": "string", "description": "A short list of things a separate checker can run or look at to see that the card is done." },
        "priority": { "type": "integer", "enum": [1, 2, 3], "description": "1 is first, 3 is last." },
        "uses": { "type": "array", "items": { "type": "string" }, "description": "Programs only one card can use at a time, such as unity or blender. Leave out for ordinary code." },
        "images": { "type": "array", "items": { "type": "string" }, "description": "Full paths of pictures the person gave you that a worker needs to see." },
        "try_out": { "type": "boolean", "description": "true for something only the person can judge, such as how it feels in a headset or with real players. No worker takes it. It waits under Needs you once the cards it depends on are done, and nothing ever waits for it: turning this on frees the cards that did. Put what to open and do in body, and a short list of what to look at in done_when." },
        "depends_on": { "type": "array", "items": { "type": "integer" }, "description": "Ids of existing cards that must be done first." },
    })
}

pub fn list() -> Vec<Value> {
    let mut new = fields();
    new["after"] = json!({ "type": "array", "items": { "type": "integer" }, "description": "Positions (starting at 0) of earlier cards in this same call that must be done first." });
    new["ready"] = json!({ "type": "boolean", "description": "true puts it in Todo, where workers pick it up. false leaves it in Ideas." });
    let mut edit = fields();
    edit.as_object_mut().expect("fields is an object").remove("said");
    edit["id"] = json!({ "type": "integer" });
    vec![
        tool(
            "add_cards",
            "Add cards to the board, all or none. At most 10 a call: for more, call it again and link to the ones already there with depends_on.",
            json!({ "cards": { "type": "array", "minItems": 1, "items": { "type": "object", "properties": new, "required": ["title", "body", "said", "ready"] } } }),
            &["cards"],
        ),
        tool("list_cards", "See the whole board, column by column.", json!({}), &[]),
        tool("edit_card", "Change a card in Ideas or Todo, or the words of a try_out card the person has in front of them. Only the fields you give change.", edit, &["id"]),
        tool(
            "move_card",
            "Move a card that nobody has started: to todo (workers may take it), to idea (parked), or to archived (dropped).",
            json!({ "id": { "type": "integer" }, "to": { "type": "string", "enum": ["todo", "idea", "archived"] } }),
            &["id", "to"],
        ),
        tool(
            "reply_to_card",
            "Send the person's own answer or change request to a card in Needs you, which puts its worker back to work. Only pass on what the person said; never answer for them.",
            json!({ "id": { "type": "integer" }, "text": { "type": "string" } }),
            &["id", "text"],
        ),
    ]
}
