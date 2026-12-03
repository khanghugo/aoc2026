pub fn text_to_lines(s: &str) -> Vec<&str> {
    s.trim().split('\n').collect()
}

use std::collections::HashMap;
use std::hash::Hash;

pub fn frequency_map<T>(v: &[T]) -> HashMap<T, usize>
where
    T: Eq + Hash + Clone,
{
    let mut hm = HashMap::<T, usize>::new();

    v.iter().for_each(|x| {
        *hm.entry(x.clone()).or_insert(0) += 1;
    });

    hm
}

pub fn frequency_vector<T>(v: &[T]) -> Vec<(T, usize)>
where
    T: Eq + Hash + Clone,
{
    let hm = frequency_map(v);

    let mut hm_to_vec: Vec<_> = hm.into_iter().map(|(k, v)| (k, v)).collect();
    hm_to_vec.sort_by(|(_, c1), (_, c2)| c1.cmp(c2));

    return hm_to_vec;
}
