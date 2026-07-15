const std = @import("std");
const Allocator = std.mem.Allocator;
const List = std.array_list.Managed;
const Map = std.AutoHashMap;

const aoc = @import("aoc");
const answer = aoc.answer;

const Order = struct {
    allocator: Allocator,
    pages: List(usize),

    fn init(allocator: Allocator, line: []const u8) !Order {
        var pages = List(usize).init(allocator);
        var it = std.mem.splitScalar(u8, line, ',');
        while (it.next()) |page| {
            try pages.append(try aoc.util.decimal(usize, page));
        }
        return .{
            .allocator = allocator,
            .pages = pages,
        };
    }

    fn middle(self: Order) usize {
        return self.pages.items[self.pages.items.len / 2];
    }

    fn valid(self: Order, rules: Map(usize, List(usize))) !bool {
        var seen = aoc.Set(usize).init(self.allocator);
        for (self.pages.items) |page| {
            try seen.add(page);
            if (rules.get(page)) |illegal| {
                for (illegal.items) |p| {
                    if (seen.contains(p)) {
                        return false;
                    }
                }
            }
        }
        return true;
    }

    fn fix(self: *Order, deps: Map(usize, List(usize))) !Order {
        var pages = List(usize).init(self.allocator);
        while (self.pages.items.len > 0) {
            try pages.append(self.next(deps).?);
        }
        return .{
            .allocator = self.allocator,
            .pages = pages,
        };
    }

    fn next(self: *Order, deps: Map(usize, List(usize))) ?usize {
        for (self.pages.items, 0..) |page, i| {
            const remove = if (deps.get(page)) |illegal| !self.has(illegal) else true;
            if (remove) {
                return self.pages.orderedRemove(i);
            }
        }
        return null;
    }

    fn has(self: *Order, pages: List(usize)) bool {
        for (pages.items) |page| {
            if (std.mem.containsAtLeast(usize, self.pages.items, 1, &.{page})) {
                return true;
            }
        }
        return false;
    }
};

pub fn main(init: std.process.Init) !void {
    try answer.timer(init, solution);
}

fn solution(init: std.process.Init) !void {
    const groups = try aoc.Reader.init(init).groups();
    const rules = try parseRules(init.arena.allocator(), groups.items[0], true);
    const deps = try parseRules(init.arena.allocator(), groups.items[0], false);
    const orders = try parseOrders(init.arena.allocator(), groups.items[1]);
    answer.part1(init.io, usize, 5248, try sum(rules, deps, orders, false));
    answer.part2(init.io, usize, 4507, try sum(rules, deps, orders, true));
}

fn parseRules(allocator: Allocator, group: List([]const u8), forward: bool) !Map(usize, List(usize)) {
    var rules = Map(usize, List(usize)).init(allocator);
    for (group.items) |line| {
        var it = std.mem.splitScalar(u8, line, '|');
        const left = try aoc.util.decimal(usize, it.next().?);
        const right = try aoc.util.decimal(usize, it.next().?);
        const from = if (forward) left else right;
        const to = if (forward) right else left;
        const entry = try rules.getOrPut(from);
        if (!entry.found_existing) {
            entry.value_ptr.* = List(usize).init(allocator);
        }
        try entry.value_ptr.*.append(to);
    }
    return rules;
}

fn parseOrders(allocator: Allocator, group: List([]const u8)) !List(Order) {
    var orders = List(Order).init(allocator);
    for (group.items) |line| {
        try orders.append(try Order.init(allocator, line));
    }
    return orders;
}

fn sum(rules: Map(usize, List(usize)), deps: Map(usize, List(usize)), orders: List(Order), fix: bool) !usize {
    var result: usize = 0;
    for (orders.items) |*order| {
        const valid = try order.valid(rules);
        if (valid and !fix) {
            result += order.*.middle();
        }
        if (!valid and fix) {
            result += (try order.fix(deps)).middle();
        }
    }
    return result;
}
