use std::io::{BufReader, BufWriter, Read, Write, stdin, stdout};

fn main() {
    let mut reader = BufReader::new(stdin().lock());
    let mut writer = BufWriter::new(stdout().lock());

    // 아이디어
    // 가장 맨 끝에 벌을 두고, 그 반대편에 벌통을 두는건 안된다.
    // 7
    // 90009
    // 와 같은 형식에선, 벌이 오른쪽 맨 끝에 있든 왼쪽 맨 끝에 있든, 혹은 양쪽에 있든, 벌통까지 오면서 무조건 0을 채취하므로, 의미가 없음
    //
    // 벌의 위치가 중요하며, 벌이 벌통의 왼쪽과 오른쪽에만 있다면 벌통의 위치는 사실 중요하지 않다.
    // 그러나 위의 경우, 벌은 왼쪽이나 오른쪽 한군데에만 있고, 그 반대쪽 9에 있어야 가장 많은 꿀(18)을 얻을 수 있다.
    //
    // 생각의 전환
    // 브루트포스의 관점으로 봤을 때
    // 벌통의 위치를 먼저 찍고나서, 각 벌의 위치를 찍어서 계산한다.
    //
    // 생각의 전환2
    // 벌통의 위치를 먼저 찍고나서, 하나의 벌이 가지는 값을 배열로 계산한다
    // 달른 벌의 위치를 찍고나서, 경로가 겹친다면 그 구간의 배열에서 제거하고, 최댓값을 구한다.
    //
    // 생각의 전환3
    // 벌통의 위치를 먼저 찍을 필요가 없다
    // 애초에 벌통이 가장 양끝에 있을경우, 벌하나는 그 반대편 맨 끝에 있는게 가장 유리하고 나머지 벌 하나만 구하면되고
    // 벌통이 중간에 있다면, 벌 두마리는 양 끝에 있는게 가장 유리하다
    //
    // 생각의 전환4
    // 애초에 케이스 3개로 나뉜다
    // 벌통이 벌 사이에 있는경우
    // 벌통이 왼쪽에 있는경우
    // 벌통이 오른쪽에 있는경우
    //
    // 즉 기본배열과
    // 벌이 왼쪽에있을경우 누적합배열
    // 벌이 오른쪽에 있을경우 누적합배열을 구한당음
    // 각 케이스별로
    //
    // 벌통이 벌 사이에 있는경우, 배열전체 + 양쪽값을 제외한 가장 큰값 - 양쪽값이고
    // 벌통이 양끝에 있는경우 배열전체 - 반대쪽값 + (그 방향의 누적합 - 그자리의 값)중 가장 큰 값 을 구하면된다.

    let mut input = String::new();
    reader.read_to_string(&mut input).unwrap();
    let mut input = input.split_ascii_whitespace();

    let n = input.next().unwrap().parse::<usize>().unwrap();
    let mut v = Vec::with_capacity(n);

    input.for_each(|s| {
        v.push(s.parse::<i32>().unwrap());
    });

    let mut left_bee = vec![0; n];
    let mut right_bee = vec![0; n];

    // 벌이 왼쪽에있고 벌통이 반대쪽에 있는 경우
    for lb in (0..n - 1).rev() {
        left_bee[lb] = v[lb + 1] + left_bee[lb + 1];
    }
    // 벌이 오른쪽에 있고 벌통이 반대쪽에 있는경우
    for rb in 1..n {
        right_bee[rb] = v[rb - 1] + right_bee[rb - 1];
    }

    let result_init = {
        let mut res = 0;
        for i in 1..n - 1 {
            res += v[i];
        }
        res
    };
    let mut result = result_init;
    let mut temp = 0;
    // case1: 벌통이 가운데에 있는경우
    for i in 1..n - 1 {
        temp = temp.max(v[i]);
    }
    result += temp;

    // case2: 벌통이 오른쪽에 있는경우
    result = result.max({
        let result_init = result_init + v[n - 1];
        let mut res = 0;
        // 양쪽 끝은 벌통과, 벌이 이미 차지하고 있으므로 그 사잇값만 구해야한다
        for i in 1..n - 1 {
            res = res.max(result_init + left_bee[i] - v[i]);
        }
        res
    });

    // caser: 벌통이 왼쪽에 있는경우
    result = result.max({
        let result_init = result_init + v[0];
        let mut res = 0;
        // 양쪽 끝은 벌통과, 벌이 이미 차지하고 있으므로 그 사잇값만 구해야한다
        for i in 1..n - 1 {
            res = res.max(result_init + right_bee[i] - v[i]);
        }
        res
    });
    writer.write_all(result.to_string().as_bytes()).unwrap();
    writer.flush().unwrap();
}
