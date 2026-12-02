
with open('day1.txt') as f:
    max_sum = 0
    s = 0
    for i in f.readlines():
        if i == '\n':
            if max_sum < s:
                max_sum = s
            s = 0
        else:
            s += int(i.rstrip())

print(max_sum)



