const std = @import("std");
const Allocator = std.mem.Allocator;

const testing = std.testing;
const expectEqual = testing.expectEqual;
const expectEqualStrings = testing.expectEqualStrings;

const Color = @import("Color.zig").Color;

pub fn main(init: std.process.Init) !void {
    const allocator = init.gpa;
    const inputFile = "input.txt";

    const inputStr = try std.Io.Dir.cwd().readFileAlloc(init.io, inputFile, allocator, .unlimited);
    defer allocator.free(inputStr);

    var steps = countTotalStepsFromString(inputStr);

    std.debug.print("Steps for ", .{});
    if (inputStr.len <= 10) {
        std.debug.print("'{s}': {d}\n", .{ inputStr, steps });
    } else {
        std.debug.print("'{s}...': {d}\n", .{ inputStr[0..10], steps });
    }

    const newStr = try getMaxStepsString(allocator, inputStr);
    defer allocator.free(newStr);
    steps = countTotalStepsFromString(newStr);

    std.debug.print("Maximal steps for reordered ", .{});
    if (newStr.len <= 10) {
        std.debug.print("'{s}': {d}\n", .{ inputStr, steps });
    } else {
        std.debug.print("'{s}...': {d}\n", .{ inputStr[0..10], steps });
    }
}

fn countTotalStepsFromString(str: []const u8) usize {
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

fn getMaxStepsString(allocator: Allocator, str: []const u8) ![]const u8 {
    var colorMap: std.AutoHashMap(u8, usize) = .init(allocator);
    defer colorMap.deinit();

    // set all counts to zero
    for (Color.ORDER) |color| {
        try colorMap.put(color, 0);
    }

    // step through the input and accumulate counts
    for (str) |char| {
        if (char == '\n') continue;

        const count = colorMap.get(char).? + 1;
        colorMap.putAssumeCapacity(char, count);
    }

    // build the output string to maximize steps based on the order 'rvbgyo'
    var newStr: std.ArrayList(u8) = try .initCapacity(allocator, str.len);
    for ("rvbgyo") |color| {
        const count = colorMap.get(color).?;
        for (0..count) |_| {
            newStr.appendAssumeCapacity(color);
        }
    }

    return newStr.toOwnedSlice(allocator);
}

const TestCase = struct {
    input: []const u8,
    maxInput: ?[]const u8 = null,
    steps: usize,
};

test "part1" {
    const testCases = [_]TestCase{
        .{ .input = "obbvb", .steps = 16 },
        .{ .input = "roygbv", .steps = 11 },
        .{ .input = "vbgyor", .steps = 30 },
        .{ .input = "vvvvvv", .steps = 35 },
    };

    for (testCases) |case| {
        const steps = countTotalStepsFromString(case.input);
        try expectEqual(case.steps, steps);
    }
}

test "part2" {
    const testCases = [_]TestCase{
        .{ .input = "rybryb", .maxInput = "rrbbyy", .steps = 32 },
        .{ .input = "vrvbvg", .maxInput = "rvvvbg", .steps = 33 },
        .{ .input = "groovyyoyo", .maxInput = "rvgyyyoooo", .steps = 55 },
        .{ .input = "roygbvroygbvroygbv", .maxInput = "rrrvvvbbbgggyyyooo", .steps = 103 },
    };

    for (testCases) |case| {
        const maxInput = try getMaxStepsString(testing.allocator, case.input);
        defer testing.allocator.free(maxInput);

        try expectEqualStrings(case.maxInput.?, maxInput);

        const steps = countTotalStepsFromString(maxInput);
        try expectEqual(case.steps, steps);
    }
}
