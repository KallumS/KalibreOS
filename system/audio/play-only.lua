-- An app that may play but not listen.
--
-- It comes in on a socket of its own (kalibre/sound-play), so what it is can't
-- be claimed or hidden. It never sees an input (the permission manager in
-- walls.conf), nothing is ever joined to its ears (the first hook), and a join
-- it makes for itself is cut (the watcher), and the third time so is the app's
-- sound: it can't record the microphone, or what another app is playing.

local log = Log.open_topic ("s-kalibre")

local function plays_only (client)
  return client ~= nil and client:get_property ("pipewire.access") == "kalibre-play"
end

local clients = ObjectManager { Interest { type = "client" } }
local nodes = ObjectManager { Interest { type = "node" } }
local links = ObjectManager { Interest { type = "link" } }

local function client_of (node)
  local id = node and node:get_property ("client.id")
  if id == nil then return nil end
  return clients:lookup { Constraint { "bound-id", "=", tonumber (id), type = "gobject" } }
end

SimpleEventHook {
  name = "kalibre/play-only",
  before = { "linking/find-defined-target", "linking/find-filter-target", "linking/find-media-role-target",
             "linking/find-default-target", "linking/find-best-target", "linking/get-filter-from-target",
             "linking/prepare-link", "linking/link-target" },
  interests = { EventInterest { Constraint { "event.type", "=", "select-target" } } },
  execute = function (event)
    local si = event:get_subject ()
    if si == nil or si.properties["item.node.direction"] ~= "input" then return end
    local node = si:get_associated_proxy ("node")
    if plays_only (client_of (node)) then
      log:notice (node, "kept from listening: " .. tostring (node:get_property ("node.name")))
      event:stop_processing ()
    end
  end
}:register ()

local tries = {}
local function look (link)
  local function node (key)
    return nodes:lookup { Constraint { "bound-id", "=", tonumber (link:get_property (key)), type = "gobject" } }
  end
  local from, to = node ("link.output.node"), node ("link.input.node")
  if from == nil or to == nil then return end
  local ears = client_of (to)
  if not plays_only (ears) or from:get_property ("client.id") == to:get_property ("client.id") then return end
  log:notice (link, "cut a connection to " .. tostring (to:get_property ("node.name")))
  link:request_destroy ()
  local id = ears["bound-id"]
  tries[id] = (tries[id] or 0) + 1
  if tries[id] >= 3 then
    log:warning (ears, "kept trying to listen, so its sound was closed")
    ears:request_destroy ()
  end
end
links:connect ("object-added", function (_, link) look (link) end)
-- A link can be known before the nodes at its ends are.
nodes:connect ("object-added", function () for link in links:iterate () do look (link) end end)
clients:connect ("object-removed", function (_, client) tries[client["bound-id"]] = nil end)

clients:activate ()
nodes:activate ()
links:activate ()
