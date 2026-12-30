extern crate std;

use funcmap::{FuncMap, TryFuncMap};

use std::{
    collections::{hash_map, hash_set, HashMap, HashSet},
    hash::{BuildHasher, DefaultHasher, Hash},
};

#[test]
fn field_of_hash_map_type_is_mapped_over_key() {
    #[derive(FuncMap, Debug, PartialEq)]
    struct Test<T>(HashMap<T, ()>)
    where
        T: Eq + Hash;

    let src = Test([(T1, ())].into());
    let dst = src.func_map(|_| T2);

    assert_eq!(dst, Test([(T2, ())].into()));
}

#[test]
fn field_of_hash_map_type_is_mapped_over_value() {
    #[derive(FuncMap, Debug, PartialEq)]
    struct Test<T>(HashMap<(), T>);

    let src = Test([((), T1)].into());
    let dst = src.func_map(|_| T2);

    assert_eq!(dst, Test([((), T2)].into()));
}

#[test]
fn field_of_hash_map_type_with_custom_hasher_is_mapped_over_key() {
    #[derive(FuncMap, TryFuncMap, Debug, PartialEq)]
    struct Test<T>(HashMap<T, (), TestBuildHasher>)
    where
        T: Eq + Hash;

    let src = Test(hash_map_with_hasher(T1, ()));
    let dst = src.func_map(|_| T2);

    assert_eq!(dst, Test(hash_map_with_hasher(T2, ())));
    assert_eq!(dst.0.hasher(), &TEST_BUILD_HASHER);

    let src = Test(hash_map_with_hasher(T1, ()));
    let dst: Result<_, ()> = src.try_func_map(|_| Ok(T2));
    let dst = dst.unwrap();

    assert_eq!(dst, Test(hash_map_with_hasher(T2, ())));
    assert_eq!(dst.0.hasher(), &TEST_BUILD_HASHER);

    let src = Test(hash_map_with_hasher(T1, ()));
    let dst: Result<Test<T2>, _> = src.try_func_map(|_| Err(TestError));

    assert_eq!(dst, Err(TestError));
}

#[test]
fn field_of_hash_map_type_with_custom_hasher_is_mapped_over_value() {
    #[derive(FuncMap, TryFuncMap, Debug, PartialEq)]
    struct Test<T>(HashMap<(), T, TestBuildHasher>);

    let src = Test(hash_map_with_hasher((), T1));
    let dst = src.func_map(|_| T2);

    assert_eq!(dst, Test(hash_map_with_hasher((), T2)));
    assert_eq!(dst.0.hasher(), &TEST_BUILD_HASHER);

    let src = Test(hash_map_with_hasher((), T1));
    let dst: Result<_, ()> = src.try_func_map(|_| Ok(T2));
    let dst = dst.unwrap();

    assert_eq!(dst, Test(hash_map_with_hasher((), T2)));
    assert_eq!(dst.0.hasher(), &TEST_BUILD_HASHER);

    let src = Test(hash_map_with_hasher((), T1));
    let dst: Result<Test<T2>, _> = src.try_func_map(|_| Err(TestError));

    assert_eq!(dst, Err(TestError));
}

#[test]
fn field_of_hash_map_type_with_generic_hasher_is_mapped_over_value() {
    #[derive(FuncMap, Debug, PartialEq)]
    #[funcmap(params(T))]
    struct Test<T, S>(HashMap<(), T, S>)
    where
        S: BuildHasher;

    let src = Test(hash_map_with_hasher((), T1));
    let dst = src.func_map(|_| T2);

    assert_eq!(dst, Test(hash_map_with_hasher((), T2)));
    assert_eq!(dst.0.hasher(), &TEST_BUILD_HASHER);
}

#[test]
fn field_of_hash_map_into_iter_type_is_mapped_over_key() {
    #[derive(FuncMap, Debug)]
    struct Test<T>(hash_map::IntoIter<T, ()>);

    let src = Test(HashMap::from([(T1, ())]).into_iter());
    let dst = src.func_map(|_| T2);

    assert_eq!(dst.0.collect::<Vec<_>>(), [(T2, ())]);
}

#[test]
fn field_of_hash_map_into_iter_type_is_mapped_over_value() {
    #[derive(FuncMap, Debug)]
    struct Test<T>(hash_map::IntoIter<(), T>);

    let src = Test(HashMap::from([((), T1)]).into_iter());
    let dst = src.func_map(|_| T2);

    assert_eq!(dst.0.collect::<Vec<_>>(), [((), T2)]);
}

#[test]
fn field_of_hash_set_type_is_mapped() {
    #[derive(FuncMap, Debug, PartialEq)]
    struct Test<T>(HashSet<T>)
    where
        T: Eq + Hash;

    let src = Test([T1].into());
    let dst = src.func_map(|_| T2);

    assert_eq!(dst, Test([T2].into()));
}

#[test]
fn field_of_hash_set_type_with_custom_hasher_is_mapped() {
    #[derive(FuncMap, TryFuncMap, Debug, PartialEq)]
    struct Test<T>(HashSet<T, TestBuildHasher>)
    where
        T: Eq + Hash;

    let src = Test(hash_set_with_hasher(T1));
    let dst = src.func_map(|_| T2);

    assert_eq!(dst, Test(hash_set_with_hasher(T2)));
    assert_eq!(dst.0.hasher(), &TEST_BUILD_HASHER);

    let src = Test(hash_set_with_hasher(T1));
    let dst: Result<_, ()> = src.try_func_map(|_| Ok(T2));
    let dst = dst.unwrap();

    assert_eq!(dst, Test(hash_set_with_hasher(T2)));
    assert_eq!(dst.0.hasher(), &TEST_BUILD_HASHER);

    let src = Test(hash_set_with_hasher(T1));
    let dst: Result<Test<T2>, _> = src.try_func_map(|_| Err(TestError));

    assert_eq!(dst, Err(TestError));
}

#[test]
fn field_of_hash_set_into_iter_type_is_mapped() {
    #[derive(FuncMap, Debug)]
    struct Test<T>(hash_set::IntoIter<T>);

    let src = Test(HashSet::from([T1]).into_iter());
    let dst = src.func_map(|_| T2);

    assert_eq!(dst.0.collect::<Vec<_>>(), [T2]);
}

#[derive(Debug, Eq, Hash, PartialEq)]
struct T1;

#[derive(Debug, Eq, Hash, PartialEq)]
struct T2;

#[derive(Debug, PartialEq)]
struct TestError;

/// A [`BuildHasher`] that is distinguishable by its state and deliberately
/// doesn't implement [`Default`]
#[derive(Clone, Debug, PartialEq)]
struct TestBuildHasher(u32);

const TEST_BUILD_HASHER: TestBuildHasher = TestBuildHasher(42);

impl BuildHasher for TestBuildHasher {
    type Hasher = DefaultHasher;

    fn build_hasher(&self) -> Self::Hasher {
        DefaultHasher::new()
    }
}

fn hash_map_with_hasher<K, V>(key: K, value: V) -> HashMap<K, V, TestBuildHasher>
where
    K: Eq + Hash,
{
    let mut hash_map = HashMap::with_hasher(TEST_BUILD_HASHER);
    hash_map.insert(key, value);
    hash_map
}

fn hash_set_with_hasher<T>(value: T) -> HashSet<T, TestBuildHasher>
where
    T: Eq + Hash,
{
    let mut hash_set = HashSet::with_hasher(TEST_BUILD_HASHER);
    hash_set.insert(value);
    hash_set
}
