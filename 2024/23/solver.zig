const std = @import("std");
const Allocator = std.mem.Allocator;
const List = std.array_list.Managed;
const Map = std.StringHashMap;

const aoc = @import("aoc");
const answer = aoc.answer;

const Graph = struct {
    allocator: Allocator,
    random: std.Random,
    nodes: aoc.Set([]const u8),
    edges: Map(aoc.Set([]const u8)),
    cliques: List(aoc.Set([]const u8)),

    fn init(allocator: Allocator, random: std.Random) Graph {
        return .{
            .allocator = allocator,
            .random = random,
            .nodes = aoc.Set([]const u8).init(allocator),
            .edges = Map(aoc.Set([]const u8)).init(allocator),
            .cliques = List(aoc.Set([]const u8)).init(allocator),
        };
    }

    fn add(self: *Graph, line: []const u8) !void {
        var it = std.mem.splitScalar(u8, line, '-');
        const left = it.next().?;
        const right = it.next().?;
        try self.addEdge(left, right);
        try self.addEdge(right, left);
    }

    fn addEdge(self: *Graph, from: []const u8, to: []const u8) !void {
        try self.nodes.add(from);
        var entry = try self.edges.getOrPut(from);
        if (!entry.found_existing) {
            entry.value_ptr.* = aoc.Set([]const u8).init(self.allocator);
        }
        try entry.value_ptr.add(to);
    }

    // https://en.wikipedia.org/wiki/Bron%E2%80%93Kerbosch_algorithm
    fn bronKerbosch(self: *Graph, r: aoc.Set([]const u8), p: *aoc.Set([]const u8), x: *aoc.Set([]const u8)) !void {
        // if P and X are both empty then
        if (p.size() == 0 and x.size() == 0) {
            // report R as a maximal clique
            try self.cliques.append(r);
            return;
        }
        // choose a pivot vertex u in P ⋃ X
        const i = self.random.uintLessThan(usize, p.size() + x.size());
        const u = if (i < p.size()) p.nth(i) else x.nth(i - p.size());
        // P \ N(u)
        var p_nu = try p.clone();
        p_nu.difference(self.edges.get(u).?);
        // for each vertex v in P \ N(u) do
        var it = p_nu.iterator();
        while (it.next()) |vertex| {
            const v = vertex.*;
            // R ⋃ {v}
            var r_v = try r.clone();
            try r_v.add(v);
            // P ⋂ N(v)
            var p_nv = try p.intersection(self.edges.get(v).?);
            // X ⋂ N(v)
            var x_nv = try x.intersection(self.edges.get(v).?);
            // BronKerbosch(R ⋃ {v}, P ⋂ N(v), X ⋂ N(v))
            try self.bronKerbosch(r_v, &p_nv, &x_nv);
            // P := P \ {v}
            p.remove(v);
            // X := X ⋃ {v}
            try x.add(v);
        }
    }
};

pub fn main(init: std.process.Init) !void {
    try answer.timer(init, solution);
}

fn solution(init: std.process.Init) !void {
    const lines = try aoc.Reader.init(init).stringLines();
    const cliques = try getCliques(init.io, init.arena.allocator(), lines);
    answer.part1(init.io, usize, 1215, try part1(init.arena.allocator(), cliques));
    answer.part2(init.io, []const u8, "bm,by,dv,ep,ia,ja,jb,ks,lv,ol,oy,uz,yt", try part2(init.arena.allocator(), cliques));
}

fn getCliques(io: std.Io, allocator: Allocator, lines: List([]const u8)) !List(aoc.Set([]const u8)) {
    const random_source: std.Random.IoSource = .{ .io = io };
    const random = random_source.interface();

    var graph = Graph.init(allocator, random);
    for (lines.items) |line| {
        try graph.add(line);
    }
    const r = aoc.Set([]const u8).init(allocator);
    var p = try graph.nodes.clone();
    var x = aoc.Set([]const u8).init(allocator);
    try graph.bronKerbosch(r, &p, &x);
    return graph.cliques;
}

fn part1(allocator: Allocator, cliques: List(aoc.Set([]const u8))) !usize {
    var result = aoc.Set([]const u8).init(allocator);
    for (cliques.items) |clique| {
        if (clique.size() >= 3 and hasChief(clique)) {
            try combinations(allocator, &result, try clique.list());
        }
    }
    return result.size();
}

fn hasChief(clique: aoc.Set([]const u8)) bool {
    var it = clique.iterator();
    while (it.next()) |v| {
        if (v.*[0] == 't') {
            return true;
        }
    }
    return false;
}

fn combinations(allocator: Allocator, result: *aoc.Set([]const u8), clique: List([]const u8)) !void {
    for (0..clique.items.len - 2) |i| {
        for (i + 1..clique.items.len - 1) |j| {
            for (j + 1..clique.items.len) |k| {
                const iv = clique.items[i];
                const jv = clique.items[j];
                const kv = clique.items[k];
                if (iv[0] == 't' or jv[0] == 't' or kv[0] == 't') {
                    var option = aoc.Set([]const u8).init(allocator);
                    try option.add(iv);
                    try option.add(jv);
                    try option.add(kv);
                    try result.add(try str(allocator, option));
                }
            }
        }
    }
}

fn part2(allocator: Allocator, cliques: List(aoc.Set([]const u8))) ![]const u8 {
    var index: usize = 0;
    for (1..cliques.items.len) |i| {
        if (cliques.items[i].size() > cliques.items[index].size()) {
            index = i;
        }
    }
    return try str(allocator, cliques.items[index]);
}

fn str(allocator: Allocator, nodes: aoc.Set([]const u8)) ![]const u8 {
    const result = try nodes.list();
    std.mem.sort([]const u8, result.items, {}, stringLessThan);
    return std.mem.join(allocator, ",", result.items);
}

fn stringLessThan(_: void, lhs: []const u8, rhs: []const u8) bool {
    return std.mem.order(u8, lhs, rhs) == .lt;
}
