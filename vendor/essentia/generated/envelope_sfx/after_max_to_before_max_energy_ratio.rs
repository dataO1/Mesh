/// This algorithm computes the ratio between the pitch energy after the pitch
/// maximum and the pitch energy before the pitch maximum. Sounds having an
/// monotonically ascending pitch or one unique pitch will show a value of (0,1],
/// while sounds having a monotonically descending pitch will show a value of
/// [1,inf). In case there is no energy before the max pitch, the algorithm will
/// return the energy after the maximum pitch.
///
/// The algorithm throws exception when input is either empty or contains only
/// zeros.
#[allow(dead_code)]
pub struct AfterMaxToBeforeMaxEnergyRatio<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> AfterMaxToBeforeMaxEnergyRatio<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        AfterMaxToBeforeMaxEnergyRatio<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(AfterMaxToBeforeMaxEnergyRatio {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> AfterMaxToBeforeMaxEnergyRatio<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `pitch`: the array of pitch values [Hz]
    pub fn compute(
        &mut self,
        pitch: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<
        AfterMaxToBeforeMaxEnergyRatioResult<'a, '_>,
        crate::algorithm::ComputeError,
    > {
        self.algorithm.set_input("pitch", pitch)?;
        Ok(AfterMaxToBeforeMaxEnergyRatioResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for AfterMaxToBeforeMaxEnergyRatio<'a, crate::Initialized> {
    type Output = AfterMaxToBeforeMaxEnergyRatio<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("AfterMaxToBeforeMaxEnergyRatio")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct AfterMaxToBeforeMaxEnergyRatioResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> AfterMaxToBeforeMaxEnergyRatioResult<'algorithm, 'result> {
    /// Get the `afterMaxToBeforeMaxEnergyRatio` output from the computation result.
    ///
    /// # Description
    ///
    /// the ratio between the pitch energy after the pitch maximum to the pitch energy
    /// before the pitch maximum
    pub fn after_max_to_before_max_energy_ratio(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("afterMaxToBeforeMaxEnergyRatio")?)
    }
}
