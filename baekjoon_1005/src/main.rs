use std::{
    cell::RefCell,
    collections::BTreeSet,
    io::{BufReader, BufWriter, Read, Write, stdin, stdout},
    ops::{Deref, DerefMut},
    rc::Rc,
};

fn main() {
    // 전략
    // 위상정렬문제이므로, Node 구조체를 구현하고, 진입차수와 진출차수를 구현
    // 진입차수가 0인 것들을 모아서 동시에 실행해야한다 (이후 건설중으로 부름)
    // 진입차수가 0인 것들은 따로 모아서 그중 가장 적은 시간이 들어가는걸 구한다음 시간에서 차감한다
    // 완료된 Node는 진출차수로 들어가, 해당하는 진입차수를 제거하고, 진입차수가 없다면, Node를 건설중으로 이동한다
    // 건설중을 포함한 남은 Node가 없으면 종료한다.
    let mut input = String::new();
    let mut reader = BufReader::new(stdin().lock());
    let mut writer = BufWriter::new(stdout().lock());

    reader.read_to_string(&mut input).unwrap();
    let mut input = input
        .split_ascii_whitespace()
        .flat_map(|s| s.parse::<i32>());

    let t = input.next().unwrap();

    for ti in (0..t).rev() {
        let n = input.next().unwrap();
        let k = input.next().unwrap();
        let w;

        // 사실 이렇게 하지말고, index 번호로 저장하고 관리하는게 더 빨르고 좋은거같지만
        // 가장 직관적으로 객체 자체를 전달하는게 뉴비입장에서 더 잘 보이기 때문에 이렇게 한다
        let mut nodes = RcNodeBTressSet::new();
        let mut building_nodes = RcNodeBTressSet::new();
        let mut result = 0;

        for ni in 0..n {
            nodes.insert(Rc::new(RefCell::new(Node {
                d: input.next().unwrap(),
                n: ni + 1,
                input: RcNodeBTressSet::new(),
                output: RcNodeBTressSet::new(),
            })));
        }

        for _ in 0..k {
            let xnod = nodes
                .get(Node {
                    n: input.next().unwrap(),
                    d: 0,
                    input: RcNodeBTressSet::new(),
                    output: RcNodeBTressSet::new(),
                })
                .unwrap();
            let ynod = nodes
                .get(Node {
                    n: input.next().unwrap(),
                    d: 0,
                    input: RcNodeBTressSet::new(),
                    output: RcNodeBTressSet::new(),
                })
                .unwrap();

            xnod.borrow_mut().output.insert(ynod.clone());
            ynod.borrow_mut().input.insert(xnod.clone());
        }

        w = input.next().unwrap();

        'over: loop {
            // 제거될 노드들을 기록하는 트리
            let mut remove_nodes = BTreeSet::new();
            // 현재 가장 작은 건설시간
            let mut d_min = i32::MAX;

            // 진입차수가 없는 노드를 찾는다
            for node in nodes.iter() {
                if node.borrow().input.is_empty() {
                    building_nodes.insert(Rc::clone(&node));
                }
            }

            // 건설중인 노드중 남은시간이 가장 적은 노드를 찾는다
            for node in building_nodes.iter() {
                d_min = d_min.min(node.borrow().d);
            }

            // 총 건설시간 총량에 더한다
            result += d_min;

            // 건설중인 노드들의 남은시간을 차감한다
            for node in building_nodes.iter() {
                node.borrow_mut().d -= d_min;
                if node.borrow().d <= 0 {
                    // 만약 제거된 노드가 w라면 굳이 더 진행할 필요가 없으므로 종료
                    if node.borrow().n == w {
                        if ti != 0 {
                            writer
                                .write(format!("{}\n", result).to_string().as_bytes())
                                .unwrap();
                        } else {
                            writer.write(result.to_string().as_bytes()).unwrap();
                        }
                        break 'over;
                    }

                    // 남는시간이 0이하인 노드의 진출차수의 진입차수를 제거한다
                    for out_node in node.borrow().output.iter() {
                        out_node.borrow_mut().input.remove(node);
                    }
                    // 건설이 완료된 노드는 대기열에서 제거하기위해 제거트리에 넣는다
                    remove_nodes.insert(node.clone());
                }
            }

            for r in remove_nodes.into_iter() {
                building_nodes.remove(&r);
                nodes.remove(&r);
            }
        }
    }
}

struct RcNodeBTressSet(BTreeSet<Rc<RefCell<Node>>>);
impl RcNodeBTressSet {
    fn new() -> Self {
        Self(BTreeSet::new())
    }
    fn get(&self, value: Node) -> Option<&Rc<RefCell<Node>>> {
        let value = Rc::new(RefCell::new(value));
        self.0.get(&value)
    }
}
impl Deref for RcNodeBTressSet {
    type Target = BTreeSet<Rc<RefCell<Node>>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for RcNodeBTressSet {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

struct Node {
    pub d: i32,
    pub n: i32,
    pub input: RcNodeBTressSet,
    pub output: RcNodeBTressSet,
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.n.eq(&other.n)
    }
}
impl Eq for Node {}
impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.n.partial_cmp(&other.n)
    }
}
impl Ord for Node {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(other).unwrap()
    }
}
