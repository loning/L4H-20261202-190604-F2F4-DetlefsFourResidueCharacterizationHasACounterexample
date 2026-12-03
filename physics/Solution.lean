import Target

theorem wishpool_disproof : ¬ wishpool_target_prop := by
  intro h
  exact (by decide : ¬ ((1 : Int) + (-1)).natAbs = (1 : Int).natAbs + (-1 : Int).natAbs) (h 1 (-1))
