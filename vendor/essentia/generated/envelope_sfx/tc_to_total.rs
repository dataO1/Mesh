/// This algorithm calculates the ratio of the temporal centroid to the total length
/// of a signal envelope. This ratio shows how the sound is 'balanced'. Its value
/// is close to 0 if most of the energy lies at the beginning of the sound (e.g.
/// decrescendo or impulsive sounds), close to 0.5 if the sound is symetric (e.g.
/// 'delta unvarying' sounds), and close to 1 if most of the energy lies at the end
/// of the sound (e.g. crescendo sounds).
///
/// Please note that the TCToTotal ratio will return 0.5 for a zero signal (a signal
/// consisting of only zeros) as 0.5 is the middle point of the signal. TCToTotal is
/// not defined for a signal of less than 2 elements.An exception is thrown if the
/// given envelope's size is not larger than 1.
///
/// This algorithm is intended to be plugged after the Envelope algorithm
#[allow(dead_code)]
pub struct TcToTotal<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> TcToTotal<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<TcToTotal<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(TcToTotal {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> TcToTotal<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `envelope`: the envelope of the signal (its length must be greater than 1
    pub fn compute(
        &mut self,
        envelope: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<TcToTotalResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("envelope", envelope)?;
        Ok(TcToTotalResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for TcToTotal<'a, crate::Initialized> {
    type Output = TcToTotal<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("TCToTotal")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct TcToTotalResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> TcToTotalResult<'algorithm, 'result> {
    /// Get the `TCToTotal` output from the computation result.
    ///
    /// # Description
    ///
    /// the temporal centroid to total length ratio
    pub fn tc_to_total(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("TCToTotal")?)
    }
}
