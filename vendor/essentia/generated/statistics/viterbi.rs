/// This algorithm estimates the most-likely path by Viterbi algorithm. It is used
/// in PitchYinProbabilistiesHMM algorithm.
///
/// This Viterbi algorithm returns the most likely path. The internal variable
/// calculation uses double for a better precision.
///
/// References:
///   [1] M. Mauch and S. Dixon, "pYIN: A Fundamental Frequency Estimator
///   Using Probabilistic Threshold Distributions," in Proceedings of the
///   IEEE International Conference on Acoustics, Speech, and Signal Processing
///   (ICASSP 2014)Project Report, 2004
#[allow(dead_code)]
pub struct Viterbi<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Viterbi<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Viterbi<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Viterbi {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Viterbi<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `from_index`: the transition matrix from index
    /// * `transition_probabilities`: the transition probabilities matrix
    /// * `initialization`: the initialization
    /// * `to_index`: the transition matrix to index
    /// * `observation_probabilities`: the observation probabilities
    pub fn compute(
        &mut self,
        from_index: impl crate::data::TryIntoDataContainer<crate::phantom::VectorInt>,
        transition_probabilities: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorFloat,
        >,
        initialization: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorFloat,
        >,
        to_index: impl crate::data::TryIntoDataContainer<crate::phantom::VectorInt>,
        observation_probabilities: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
    ) -> Result<ViterbiResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("from_index", from_index)?;
        self.algorithm.set_input("transition_probabilities", transition_probabilities)?;
        self.algorithm.set_input("initialization", initialization)?;
        self.algorithm.set_input("to_index", to_index)?;
        self.algorithm
            .set_input("observation_probabilities", observation_probabilities)?;
        Ok(ViterbiResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Viterbi<'a, crate::Initialized> {
    type Output = Viterbi<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Viterbi")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ViterbiResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ViterbiResult<'algorithm, 'result> {
    /// Get the `path` output from the computation result.
    ///
    /// # Description
    ///
    /// the decoded path
    pub fn path(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorInt>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("path")?)
    }
}
