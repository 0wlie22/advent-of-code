values = {
    'AX': 3,
    'BY': 3,
    'CZ': 3,
    'AZ': 0,
    'BX': 0,
    'CY': 0,
    'AY': 6,
    'BZ': 6,
    'CX': 6
}

with open('day2.txt') as f:
    s = 0
    for i in f.readlines():
        a = i[:1]
        b = i[2:3]
        res = a + b
        if res != "\n":
            s += values[res]
        match b:
            case 'X': s += 1
            case 'Y': s += 2
            case 'Z': s += 3
print(s)
