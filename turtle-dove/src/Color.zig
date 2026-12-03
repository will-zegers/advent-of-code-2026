const std = @import("std");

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
            else => {
                unreachable;
            },
        };
    }

    pub fn stepsTo(self: Color, next: Color) usize {
        if (self.is(next)) {
            return COUNT;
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
