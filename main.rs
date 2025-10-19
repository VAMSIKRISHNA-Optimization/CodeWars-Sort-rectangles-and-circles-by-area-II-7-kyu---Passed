use either::Either;

fn sort_by_area(seq: &[Either<(f64, f64), f64>]) -> Vec<Either<(f64, f64), f64>> 
{
    
    
    let mut areas: Vec<f64>     = Vec::new();
    let mut indices: Vec<usize> = (0..seq.len()).collect();
    
    for ind in 0..seq.len()
    {
        match seq[ind]
        {
            Either::Left((l, b))  => areas.push(l*b),
            Either::Right(r)      => areas.push(3.14159265358979323846264338327950288_f64*r*r),
        }
    }
    
    //indices.sort_by(|&x, &y| areas[x].cmp(&areas[y]));
    //indices.sort_by_key(|&i| &areas[i]);
    indices.sort_by(|&x, &y| areas[x].partial_cmp(&areas[y]).unwrap());
    
    let mut answer: Vec<Either<(f64, f64), f64>> = Vec::new();
    
    for index in indices
    {
       answer.push(seq[index]);
    }
    
    return answer
}


fn main()
{
    let seq = &[ Either::Left((4.23, 6.43)), Either::Right(1.23), Either::Right(3.444), Either::Left((1.342, 3.212)) ]; // ( rectangle, circle, circle, rectangle )
    sort_by_area(seq);
    //println!("{:?}", seq[0]);
}
