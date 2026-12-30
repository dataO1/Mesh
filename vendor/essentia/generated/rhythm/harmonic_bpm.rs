/// This algorithm extracts bpms that are harmonically related to the tempo given by
/// the 'bpm' parameter.
/// The algorithm assumes a certain bpm is harmonically related to parameter bpm,
/// when the greatest common divisor between both bpms is greater than threshold.
/// The 'tolerance' parameter is needed in order to consider if two bpms are
/// related. For instance, 120, 122 and 236 may be related or not depending on how
/// much tolerance is given
///
/// References:
///   [1] Greatest common divisor - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Greatest_common_divisor
#[allow(dead_code)]
pub struct HarmonicBpm<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> HarmonicBpm<'a, crate::Initialized> {
    /// Sets the `threshold` parameter.
    ///
    /// bpm threshold below which greatest common divisors are discarded
    pub fn threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("threshold", value)?;
        Ok(self)
    }
    /// Sets the `tolerance` parameter.
    ///
    /// percentage tolerance to consider two bpms are equal or equal to a harmonic
    pub fn tolerance(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("tolerance", value)?;
        Ok(self)
    }
    /// Sets the `bpm` parameter.
    ///
    /// the bpm used to find its harmonics
    pub fn bpm(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("bpm", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        HarmonicBpm<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(HarmonicBpm {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> HarmonicBpm<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `bpms`: list of bpm candidates
    pub fn compute(
        &mut self,
        bpms: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<HarmonicBpmResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("bpms", bpms)?;
        Ok(HarmonicBpmResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for HarmonicBpm<'a, crate::Initialized> {
    type Output = HarmonicBpm<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("HarmonicBpm")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct HarmonicBpmResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> HarmonicBpmResult<'algorithm, 'result> {
    /// Get the `harmonicBpms` output from the computation result.
    ///
    /// # Description
    ///
    /// a list of bpms which are harmonically related to the bpm parameter
    pub fn harmonic_bpms(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("harmonicBpms")?)
    }
}
