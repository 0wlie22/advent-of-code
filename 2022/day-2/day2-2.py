values = {
    'AX': 3,
    'BY': 2,
    'CZ': 1,
    'AZ': 2,
    'BX': 1,
    'CY': 3,
    'AY': 1,
    'BZ': 3,
    'CX': 2
}
# Rock Paper Scissors
# X-lose Y-draw Z-win

with open('day2.txt') as f:
    s = 0
    for i in f.readlines():
        a = i[:1]
        b = i[2:3]
        res = a + b
        if res != "\n":
            s += values[res]
        match b:
            case 'X': s += 0
            case 'Y': s += 3
            case 'Z': s += 6
print(s)
