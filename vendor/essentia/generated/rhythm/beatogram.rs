/// This algorithm filters the loudness matrix given by BeatsLoudness algorithm in
/// order to keep only the most salient beat band representation.
/// This algorithm has been found to be useful for estimating time signatures.
///
/// Quality: experimental (not evaluated, do not use)
#[allow(dead_code)]
pub struct Beatogram<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Beatogram<'a, crate::Initialized> {
    /// Sets the `size` parameter.
    ///
    /// number of beats for dynamic filtering
    pub fn size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("size", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Beatogram<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Beatogram {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Beatogram<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `loudness`: the loudness at each beat
    /// * `loudness_band_ratio`: matrix of loudness ratios at each band and beat
    pub fn compute(
        &mut self,
        loudness: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        loudness_band_ratio: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
    ) -> Result<BeatogramResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("loudness", loudness)?;
        self.algorithm.set_input("loudness_band_ratio", loudness_band_ratio)?;
        Ok(BeatogramResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Beatogram<'a, crate::Initialized> {
    type Output = Beatogram<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Beatogram")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct BeatogramResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> BeatogramResult<'algorithm, 'result> {
    /// Get the `beatogram` output from the computation result.
    ///
    /// # Description
    ///
    /// filtered matrix loudness
    pub fn beatogram(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("beatogram")?)
    }
}
