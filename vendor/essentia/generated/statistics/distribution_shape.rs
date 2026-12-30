/// This algorithm computes the spread (variance), skewness and kurtosis of an array
/// given its central moments. The extracted features are good indicators of the
/// shape of the distribution. For the required input see CentralMoments algorithm.
/// The size of the input array must be at least 5. An exception will be thrown
/// otherwise.
///
/// References:
///   [1] G. Peeters, "A large set of audio features for sound description
///   (similarity and classification) in the CUIDADO project," CUIDADO I.S.T.
///   Project Report, 2004.
///
///   [2] Variance - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Variance
///
///   [3] Skewness - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Skewness
///
///   [4] Kurtosis - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Kurtosis
#[allow(dead_code)]
pub struct DistributionShape<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> DistributionShape<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        DistributionShape<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(DistributionShape {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> DistributionShape<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `central_moments`: the central moments of a distribution
    pub fn compute(
        &mut self,
        central_moments: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorFloat,
        >,
    ) -> Result<DistributionShapeResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("central_moments", central_moments)?;
        Ok(DistributionShapeResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for DistributionShape<'a, crate::Initialized> {
    type Output = DistributionShape<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("DistributionShape")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct DistributionShapeResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> DistributionShapeResult<'algorithm, 'result> {
    /// Get the `kurtosis` output from the computation result.
    ///
    /// # Description
    ///
    /// the kurtosis of the distribution
    pub fn kurtosis(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("kurtosis")?)
    }
    /// Get the `skewness` output from the computation result.
    ///
    /// # Description
    ///
    /// the skewness of the distribution
    pub fn skewness(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("skewness")?)
    }
    /// Get the `spread` output from the computation result.
    ///
    /// # Description
    ///
    /// the spread (variance) of the distribution
    pub fn spread(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("spread")?)
    }
}
