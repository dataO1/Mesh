/// This algorithm calculates the flatness coefficient of a signal envelope.
///
/// There are two thresholds defined: a lower one at 20% and an upper one at 95%.
/// The thresholds yield two values: one value which has 20% of the total values
/// underneath, and one value which has 95% of the total values underneath. The
/// flatness coefficient is then calculated as the ratio of these two values. This
/// algorithm is meant to be plugged after Envelope algorithm, however in streaming
/// mode a RealAccumulator algorithm should be connected in between the two.
/// In the current form the algorithm can't be calculated in streaming mode, since
/// it would violate the streaming mode policy of having low memory consumption.
///
/// An exception is thrown if the input envelope is empty.
#[allow(dead_code)]
pub struct FlatnessSfx<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> FlatnessSfx<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        FlatnessSfx<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(FlatnessSfx {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> FlatnessSfx<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `envelope`: the envelope of the signal
    pub fn compute(
        &mut self,
        envelope: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<FlatnessSfxResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("envelope", envelope)?;
        Ok(FlatnessSfxResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for FlatnessSfx<'a, crate::Initialized> {
    type Output = FlatnessSfx<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("FlatnessSFX")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct FlatnessSfxResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> FlatnessSfxResult<'algorithm, 'result> {
    /// Get the `flatness` output from the computation result.
    ///
    /// # Description
    ///
    /// the flatness coefficient
    pub fn flatness(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("flatness")?)
    }
}
