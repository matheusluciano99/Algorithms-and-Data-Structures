fn find_best_cut(n:usize, prices:&[usize]) -> Vec<usize>{
    
    let mut revenues = vec![0;n+1];
    let mut first_piece = vec![0;n+1];

    for length in 1..=n{
        let mut best_revenue = prices[length - 1];
        first_piece[length] = length;

        for piece in 1..=length {
            let revenue = prices[piece - 1] + revenues[length-piece];
            if revenue > best_revenue {
                best_revenue = revenue;
                first_piece[length] = piece;
            }
        }
        revenues[length] = best_revenue;
    }

    let mut cuts:Vec<usize> = vec![];
    let mut remaining = n;

    while remaining > 0 {
        
        cuts.push(first_piece[remaining]);
        remaining -= first_piece[remaining];
    }
    
    cuts
}

#[test]
fn test_find_best_cut(){
    let prices = [1, 5, 8, 9, 10, 11, 12];
    let mut cuts = find_best_cut(7, &prices);

    cuts.sort_unstable();
    assert_eq!(cuts, vec![2, 2, 3]);
}