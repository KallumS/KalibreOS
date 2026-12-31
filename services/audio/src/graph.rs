//! PipeWire's graph, as pw-dump tells it: who is here, their ports, and what
//! is joined to what.

use kos_bus::{Fault, Result};
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Graph {
    nodes: BTreeMap<u64, Value>,
    ports: BTreeMap<u64, Port>,
    links: BTreeMap<u64, (u64, u64)>,
    defaults: BTreeMap<String, String>,
}

#[derive(Clone, PartialEq)]
struct Port {
    node: u64,
    name: String,
    shown: String,
    out: bool,
    midi: bool,
    monitor: bool,
}

fn word<'a>(props: &'a Value, keys: &[&str]) -> &'a str {
    keys.iter().filter_map(|k| props[*k].as_str()).find(|s| !s.is_empty()).unwrap_or("")
}

impl Graph {
    /// Takes in what changed; true when something the person could see did.
    pub fn take(&mut self, part: Vec<Value>) -> bool {
        let mut seen = false;
        for o in part {
            let Some(id) = o["id"].as_u64() else { continue };
            let kind = o["type"].as_str().unwrap_or("");
            if o["info"].is_null() && !kind.ends_with("Metadata") {
                seen |= self.nodes.remove(&id).is_some() | self.ports.remove(&id).is_some() | self.links.remove(&id).is_some();
                continue;
            }
            let (info, props) = (&o["info"], &o["info"]["props"]);
            if kind.ends_with("Node") {
                let class = word(props, &["media.class"]);
                if class.is_empty() {
                    continue; // PipeWire's own drivers
                }
                let level = &info["params"]["Props"][0];
                let volume = level["channelVolumes"][0].as_f64().map(f64::cbrt);
                let node = json!({
                    "id": id,
                    "name": word(props, &["node.name"]),
                    "title": word(props, &["node.description", "application.name", "node.nick", "node.name"]),
                    "kind": match class {
                        "Audio/Sink" => "output",
                        "Audio/Source" | "Audio/Source/Virtual" => "input",
                        "Audio/Duplex" => "both",
                        c if c.starts_with("Midi") => "midi",
                        c if c.starts_with("Stream/Output") => "playing",
                        c if c.starts_with("Stream/Input") => "listening",
                        c if c.starts_with("Video") || c.contains("Video") => "video",
                        _ => "app",
                    },
                    "running": info["state"] == json!("running"),
                    "volume": volume, "mute": level["mute"],
                    "bus": props["device.bus"],
                });
                seen |= self.nodes.insert(id, node.clone()).as_ref() != Some(&node);
            } else if kind.ends_with("Port") {
                let format = word(props, &["format.dsp"]);
                let port = Port {
                    node: props["node.id"].as_u64().unwrap_or(0),
                    name: word(props, &["port.name"]).into(),
                    shown: word(props, &["port.alias", "port.name"]).rsplit(':').next().unwrap_or("").into(),
                    out: info["direction"] == json!("output"),
                    midi: format.contains("midi") || format.contains("UMP") || format.contains("control"),
                    monitor: props["port.monitor"] == json!(true),
                };
                seen |= self.ports.insert(id, port.clone()).as_ref() != Some(&port);
            } else if kind.ends_with("Link") {
                let ends = (info["output-port-id"].as_u64().unwrap_or(0), info["input-port-id"].as_u64().unwrap_or(0));
                seen |= self.links.insert(id, ends) != Some(ends);
            } else if kind.ends_with("Metadata") {
                for m in o["metadata"].as_array().into_iter().flatten() {
                    if let (Some(k), Some(n)) = (m["key"].as_str(), m["value"]["name"].as_str()) {
                        if k == "default.audio.sink" || k == "default.audio.source" {
                            seen |= self.defaults.insert(k.into(), n.into()).as_deref() != Some(n);
                        }
                    }
                }
            }
        }
        seen
    }

    fn full_name(&self, p: &Port) -> Option<String> {
        Some(format!("{}:{}", self.nodes.get(&p.node)?["name"].as_str()?, p.name))
    }

    fn port(&self, name: &str) -> Option<(u64, &Port)> {
        self.ports.iter().find(|(_, p)| self.full_name(p).as_deref() == Some(name)).map(|(i, p)| (*i, p))
    }

    /// A device's name, and whether it's the output in use; None for an app.
    pub fn device(&self, id: u64) -> Option<(&str, bool)> {
        let n = self.nodes.get(&id)?;
        let device = ["output", "input", "both"].iter().any(|k| n["kind"] == *k);
        let chosen = self.defaults.get("default.audio.sink").is_some_and(|d| n["name"] == d.as_str());
        device.then(|| (n["title"].as_str().unwrap_or("The device"), chosen))
    }

    /// The first way in or out of the device in use: `out` for a microphone's
    /// side, which sound comes out of.
    pub fn first(&self, out: bool) -> Option<String> {
        let chosen = self.defaults.get(if out { "default.audio.source" } else { "default.audio.sink" })?;
        self.ports.values().find(|p| p.out == out && !p.midi && self.nodes.get(&p.node).is_some_and(|n| n["name"] == chosen.as_str())).and_then(|p| self.full_name(p))
    }

    /// The name and title of what a port belongs to.
    pub fn owner(&self, port: &str) -> Option<(&str, &str)> {
        let n = self.nodes.get(&self.port(port)?.1.node)?;
        Some((n["name"].as_str()?, n["title"].as_str()?))
    }

    /// The ports of whatever has this name, going in or out.
    pub fn ports_of(&self, name: &str, out: bool) -> Vec<String> {
        self.ports.values().filter(|p| p.out == out && !p.monitor).filter_map(|p| self.full_name(p)).filter(|f| f.strip_prefix(name).is_some_and(|r| r.starts_with(':'))).collect()
    }

    /// Both ends are here, and they aren't joined.
    pub fn can_join(&self, from: &str, to: &str) -> bool {
        match (self.port(from), self.port(to)) {
            (Some((a, _)), Some((b, _))) => !self.links.values().any(|l| *l == (a, b)),
            _ => false,
        }
    }

    /// Says why two ports can't be joined, before PipeWire says it badly.
    pub fn check(&self, from: &str, to: &str) -> Result<()> {
        let gone = |n: &str| Fault(format!("“{n}” isn’t here. Open its app, or plug the device in, then try again."));
        let (_, a) = self.port(from).ok_or_else(|| gone(from))?;
        let (_, b) = self.port(to).ok_or_else(|| gone(to))?;
        if !a.out || b.out {
            return Err("Sound goes from an output to an input. Choose one of each.".into());
        }
        if a.midi != b.midi {
            return Err("One of these carries MIDI and the other sound. Choose two of the same kind.".into());
        }
        Ok(())
    }

    pub fn view(&self) -> Value {
        let mut nodes = vec![];
        for (id, n) in &self.nodes {
            if n["kind"] == json!("video") {
                continue;
            }
            let mut shown = n.clone();
            // An output's monitors are a copy of what it plays: not shown. An
            // input's ports are its sound, though a virtual one marks them so too.
            let side = |out: bool| -> Vec<Value> {
                self.ports
                    .values()
                    .filter(|p| p.node == *id && p.out == out && !(p.monitor && n["kind"] == json!("output")))
                    .filter_map(|p| Some(json!({"port": self.full_name(p)?, "title": p.shown, "midi": p.midi})))
                    .collect()
            };
            shown["outputs"] = json!(side(true));
            shown["inputs"] = json!(side(false));
            let chosen = |k: &str| self.defaults.get(k).map(|d| json!(d) == n["name"]).unwrap_or(false);
            shown["default"] = json!(chosen("default.audio.sink") || chosen("default.audio.source"));
            nodes.push(shown);
        }
        let links: Vec<Value> = self
            .links
            .values()
            .filter_map(|(a, b)| Some(json!([self.full_name(self.ports.get(a)?)?, self.full_name(self.ports.get(b)?)?])))
            .collect();
        json!({"nodes": nodes, "links": links})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph() -> Graph {
        let mut g = Graph::default();
        let node = |id, name, class| json!({"id": id, "type": "PipeWire:Interface:Node", "info": {"state": "running", "props": {"node.name": name, "media.class": class}}});
        let port = |id, node, name, dir, dsp| json!({"id": id, "type": "PipeWire:Interface:Port", "info": {"direction": dir, "props": {"node.id": node, "port.name": name, "format.dsp": dsp}}});
        assert!(g.take(vec![
            node(1, "Kalibre", "Stream/Output/Audio"),
            node(2, "card", "Audio/Sink"),
            port(10, 1, "out_1", "output", "32 bit float mono audio"),
            port(11, 1, "midi", "output", "32 bit raw UMP"),
            port(20, 2, "in_1", "input", "32 bit float mono audio"),
        ]));
        g
    }

    #[test]
    fn a_virtual_microphone_shows_its_ports_and_an_output_hides_its_monitors() {
        let mut g = Graph::default();
        let port = |id, node, name| json!({"id": id, "type": "PipeWire:Interface:Port", "info": {"direction": "output", "props": {"node.id": node, "port.name": name, "port.monitor": true}}});
        let node = |id, class| json!({"id": id, "type": "PipeWire:Interface:Node", "info": {"props": {"node.name": "n", "media.class": class}}});
        g.take(vec![node(1, "Audio/Source/Virtual"), node(2, "Audio/Sink"), port(3, 1, "capture"), port(4, 2, "monitor")]);
        let v = g.view();
        assert_eq!(v["nodes"][0]["outputs"].as_array().unwrap().len(), 1);
        assert_eq!(v["nodes"][1]["outputs"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn knows_the_first_way_in_and_out() {
        let mut g = graph();
        assert_eq!(g.first(false), None, "nothing's been chosen");
        g.take(vec![json!({"id": 5, "type": "PipeWire:Interface:Metadata", "metadata": [{"key": "default.audio.sink", "value": {"name": "card"}}]})]);
        assert_eq!(g.first(false).as_deref(), Some("card:in_1"));
        assert_eq!(g.owner("card:in_1"), Some(("card", "card")));
        assert_eq!(g.ports_of("Kalibre", true), ["Kalibre:out_1", "Kalibre:midi"]);
        assert!(g.ports_of("Kal", true).is_empty());
    }

    #[test]
    fn joins_what_can_be_joined_and_says_why_not() {
        let mut g = graph();
        assert!(g.can_join("Kalibre:out_1", "card:in_1"));
        assert!(g.check("Kalibre:out_1", "card:in_1").is_ok());
        assert!(g.check("card:in_1", "Kalibre:out_1").unwrap_err().0.contains("output to an input"));
        assert!(g.check("Kalibre:midi", "card:in_1").unwrap_err().0.contains("MIDI"));
        assert!(g.check("Kalibre:out_1", "gone:x").unwrap_err().0.contains("isn’t here"));
        let link = json!({"id": 30, "type": "PipeWire:Interface:Link", "info": {"output-port-id": 10, "input-port-id": 20}});
        assert!(g.take(vec![link.clone()]));
        assert!(!g.take(vec![link]), "nothing changed the second time");
        assert!(!g.can_join("Kalibre:out_1", "card:in_1"));
        assert_eq!(g.view()["links"][0], json!(["Kalibre:out_1", "card:in_1"]));
        assert!(g.take(vec![json!({"id": 2, "type": "PipeWire:Interface:Node", "info": null})]));
        assert_eq!(g.view()["nodes"].as_array().unwrap().len(), 1);
    }
}
