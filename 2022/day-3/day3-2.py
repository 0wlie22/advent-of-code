def in_both(s_a, s_b, s_c):
    a_chars = set(s_a)
    b_chars = set(s_b)
    c_chars = set(s_c)
    result = sorted(a_chars.intersection(b_chars).intersection(c_chars))
    return result[1:]


with open('day3.txt') as f:
    pr_sum = 0
    count = 0
    block_str = []
    string = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ'

    for i in f.readlines():
        if count != 3:
            block_str.append(i)
            count += 1
            if count == 3:
                sim_items = in_both(block_str[0], block_str[1], block_str[2])
                print(sim_items)
                for item in sim_items:
                    for j in range(0, len(string)):
                        if string[j] == item:
                            pr_sum += j + 1
                count = 0
                block_str = []
    print(pr_sum)


