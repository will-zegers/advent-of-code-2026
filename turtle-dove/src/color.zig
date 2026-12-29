const std = @import("std");
const Allocator = std.mem.Allocator;

const testing = std.testing;
const expectEqual = testing.expectEqual;
const expectEqualStrings = testing.expectEqualStrings;

pub const Color = enum(u8) {
    pub const ORDER: []const u8 = "rvbgyo";
    const COUNT: u3 = ORDER.len;
    R,
    O,
    Y,
    G,
    B,
    V,

    pub fn fromChar(char: u8) Color {
        return switch (char) {
            'r' => .R,
            'o' => .O,
            'y' => .Y,
            'g' => .G,
            'b' => .B,
            'v' => .V,
            else => unreachable,
        };
    }

    pub fn stepsTo(self: Color, next: Color) usize {
        if (self.is(next)) {
            return COUNT; // one full stride through
        }

        if (self.comesBefore(next)) {
            return @backingInt(next) - @backingInt(self);
        }

        return COUNT - @backingInt(self) + @backingInt(next);
    }

    fn comesBefore(self: Color, other: Color) bool {
        return @backingInt(self) < @backingInt(other);
    }

    fn is(self: Color, other: Color) bool {
        return @backingInt(self) == @backingInt(other);
    }
};

pub fn countTotalStepsFromString(str: []const u8) usize {
    var steps: usize = 0;
    var current = Color.R;
    for (str) |char| {
        if (char == '\n') break;

        const next: Color = .fromChar(char);
        steps += current.stepsTo(next);
        current = next;
    }

    return steps;
}

pub fn getMaxStepsString(allocator: Allocator, str: []const u8) ![]const u8 {
    var colorMap: std.AutoHashMap(u8, usize) = .init(allocator);
    defer colorMap.deinit();

    // set all counts to zero
    for (Color.ORDER) |clr| {
        try colorMap.put(clr, 0);
    }

    // step through the input and accumulate counts
    for (str) |char| {
        if (char == '\n') continue;

        const count = colorMap.get(char).? + 1;
        colorMap.putAssumeCapacity(char, count);
    }

    // build the output string to maximize steps based on the order 'rvbgyo'
    var newStr: std.ArrayList(u8) = try .initCapacity(allocator, str.len);
    for (Color.ORDER) |clr| {
        const count = colorMap.get(clr).?;
        for (0..count) |_| {
            newStr.appendAssumeCapacity(clr);
        }
    }

    return newStr.toOwnedSlice(allocator);
}

const TestCase = struct {
    input: []const u8,
    maxInput: ?[]const u8 = null,
    expected: usize,
};

test "countTotalStepsFromString" {
    const testCases = [_]TestCase{
        .{ .input = "obbvb", .expected = 16 },
        .{ .input = "roygbv", .expected = 11 },
        .{ .input = "vbgyor", .expected = 30 },
        .{ .input = "vvvvvv", .expected = 35 },
    };

    for (testCases) |case| {
        const steps = countTotalStepsFromString(case.input);
        try expectEqual(case.expected, steps);
    }
}

test "getMaxStepsString" {
    const testCases = [_]TestCase{
        .{ .input = "rybryb", .maxInput = "rrbbyy", .expected = 32 },
        .{ .input = "vrvbvg", .maxInput = "rvvvbg", .expected = 33 },
        .{ .input = "groovyyoyo", .maxInput = "rvgyyyoooo", .expected = 55 },
        .{ .input = "roygbvroygbvroygbv", .maxInput = "rrrvvvbbbgggyyyooo", .expected = 103 },
    };

    for (testCases) |case| {
        const maxInput = try getMaxStepsString(testing.allocator, case.input);
        defer testing.allocator.free(maxInput);

        try expectEqualStrings(case.maxInput.?, maxInput);

        const steps = countTotalStepsFromString(maxInput);
        try expectEqual(case.expected, steps);
    }
}
