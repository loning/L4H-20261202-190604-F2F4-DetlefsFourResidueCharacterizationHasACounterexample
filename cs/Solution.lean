import Target

theorem wishpool_solution : wishpool_target_prop := by
  intro xs
  exact List.length_mergeSort xs
