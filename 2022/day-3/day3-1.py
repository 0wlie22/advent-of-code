def in_both(s_a, s_b):
    a_chars = set(s_a)
    b_chars = set(s_b)
    result = sorted(a_chars.intersection(b_chars))
    return result[0]


with open('day3.txt') as f:
    index = 0
    string = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ'
    for i in f.readlines():
        mid = int(len(i) / 2)
        a = i[:mid]
        b = i[mid:]
        if a != "\n" and b != "\n":
            res = in_both(a, b)
            for j in range(0, len(string)):
                if string[j] == res:
                    index += j + 1
    print(index)



