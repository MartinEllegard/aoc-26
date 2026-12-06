pub const MAX_NEIGHBORS: usize = 4;

pub struct Graph {
    neighbors: Vec<[u32; MAX_NEIGHBORS]>,
    degrees: Vec<u8>,
}

impl Graph {
    pub fn neighbors(&self, id: u32) -> &[u32] {
        let id = id as usize;
        &self.neighbors[id][..usize::from(self.degrees[id])]
    }

    pub fn degree(&self, id: u32) -> usize {
        usize::from(self.degrees[id as usize])
    }

    /// Number of id slots (max id + 1); valid ids are below this.
    pub fn capacity(&self) -> usize {
        self.degrees.len()
    }

    /// Ids of lights that actually exist (at least one neighbour).
    pub fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.degrees
            .iter()
            .enumerate()
            .filter(|(_, &degree)| degree > 0)
            .map(|(id, _)| id as u32)
    }

    fn empty() -> Self {
        Graph {
            neighbors: Vec::new(),
            degrees: Vec::new(),
        }
    }

    fn ensure_slot(&mut self, id: u32) {
        let needed = id as usize + 1;
        if needed > self.degrees.len() {
            self.neighbors.resize(needed, [0; MAX_NEIGHBORS]);
            self.degrees.resize(needed, 0);
        }
    }

    fn add_directed(&mut self, from: u32, to: u32) {
        self.ensure_slot(from);
        let slot = from as usize;
        let degree = usize::from(self.degrees[slot]);
        assert!(
            degree < MAX_NEIGHBORS,
            "light {from} has more than {MAX_NEIGHBORS} neighbours"
        );
        self.neighbors[slot][degree] = to;
        self.degrees[slot] += 1;
    }

    fn add_edge(&mut self, a: u32, b: u32) {
        self.add_directed(a, b);
        self.add_directed(b, a);
    }
}

pub fn parse(input: &str) -> Graph {
    let mut graph = Graph::empty();
    for line in input.lines().filter(|line| !line.trim().is_empty()) {
        let (id, rest) = line
            .split_once('-')
            .expect("line must look like `id-n1,n2,...`");
        let id: u32 = id.trim().parse().expect("light id must be a number");
        for neighbor in rest.split(',') {
            let neighbor: u32 = neighbor
                .trim()
                .parse()
                .expect("neighbour id must be a number");
            graph.add_edge(id, neighbor);
        }
    }
    graph
}
