// pub trait IntoAdjacentIter<'a, T: 'a> {
//     fn iter_adjacent(&'a self, width: usize, x: usize, y: usize) -> impl Iterator<Item = &T>;
//     fn iter_adjacent_mut<'b>(
//         &'a mut self,
//         width: usize,
//         x: usize,
//         y: usize,
//     ) -> impl Iterator<Item = &mut T>
//     where
//         'a: 'b;
// }
//
// impl<'a, T: 'a> IntoAdjacentIter<'a, T> for [T] {
//     fn iter_adjacent(&'a self, width: usize, x: usize, y: usize) -> impl Iterator<Item = &T> {
//         AdjacentIdxIter::new(width, self.len() / width, x, y).map(|idx| &self[idx])
//     }
//
//     fn iter_adjacent_mut<'b>(
//         &'a mut self,
//         width: usize,
//         x: usize,
//         y: usize,
//     ) -> impl Iterator<Item = &mut T>
//     where
//         'a: 'b,
//     {
//         // AdjacentIdxIter::<'b>::new(width, self.len() / width, x, y).map(|idx| &mut self[idx])
//         todo!()
//     }
// }
//
// struct AdjacentIterMut<'a, T> {
//     slice: &'a mut [T],
//     idx: AdjacentIdxIter,
// }
//
// impl<'a, T> Iterator for AdjacentIterMut<'a, T>
// where
//     T: 'a,
// {
//     type Item = &'a mut T;
//
//     fn next(&mut self) -> Option<Self::Item> {
//         if let Some(idx) = self.idx.next() {
//             self.slice.get_mut(idx)
//         } else {
//             None
//         }
//     }
// }

pub struct AdjacentIdxIter {
    width: usize,
    rows: usize,
    x: usize,
    y: usize,
    curr: usize,
}

impl AdjacentIdxIter {
    pub fn new(width: usize, rows: usize, x: usize, y: usize) -> Self {
        Self {
            width,
            rows,
            x,
            y,
            curr: 0,
        }
    }
}

impl Iterator for AdjacentIdxIter {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        let positions = [
            (-1, -1),
            (-1, 0),
            (-1, 1),
            (0, -1),
            (0, 1),
            (1, -1),
            (1, 0),
            (1, 1),
        ];
        while self.curr < 8 {
            let curr = self.curr;
            self.curr += 1;

            let (dy, dx) = positions[curr];
            match self
                .y
                .checked_add_signed(dy)
                .zip(self.x.checked_add_signed(dx))
            {
                Some((yy, xx)) if yy < self.rows && xx < self.width => {
                    return Some(self.width * yy + xx);
                }
                _ => (),
            }
        }
        None
    }
}
