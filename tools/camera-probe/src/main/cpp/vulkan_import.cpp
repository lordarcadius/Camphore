#define VK_USE_PLATFORM_ANDROID_KHR
#include <android/hardware_buffer_jni.h>
#include <jni.h>
#include <vulkan/vulkan.h>

#include <chrono>
#include <cstdio>
#include <cstring>
#include <functional>
#include <string>
#include <utility>
#include <vector>

namespace {

constexpr uint64_t kTimeoutNs = 5'000'000'000;

/** Why the import ended. `refused` means that the phone said no, anything else that the test broke. */
struct Failure {
    bool refused;
    std::string message;
};

void check(VkResult result, const char* step) {
    if (result == VK_SUCCESS) return;
    const std::pair<VkResult, const char*> refusals[] = {
        {VK_ERROR_FORMAT_NOT_SUPPORTED, "the format"},     {VK_ERROR_INVALID_EXTERNAL_HANDLE, "the buffer"},
        {VK_ERROR_EXTENSION_NOT_PRESENT, "an extension"},  {VK_ERROR_FEATURE_NOT_PRESENT, "a feature"},
        {VK_ERROR_INCOMPATIBLE_DRIVER, "Vulkan 1.1"},
    };
    const std::string code = std::string(step) + " gave VkResult " + std::to_string(result);
    for (const auto& [refusal, what] : refusals) {
        if (result == refusal) throw Failure{true, std::string("the driver refuses ") + what + ": " + code};
    }
    throw Failure{false, code};
}

void require(bool condition, const char* message) {
    if (!condition) throw Failure{true, message};
}

/** Runs the added functions in reverse order at the end of the scope. */
class Cleanup {
public:
    ~Cleanup() {
        for (auto it = steps_.rbegin(); it != steps_.rend(); ++it) (*it)();
    }
    void add(std::function<void()> step) { steps_.push_back(std::move(step)); }
    void forget() { steps_.clear(); }

private:
    std::vector<std::function<void()>> steps_;
};

struct Gpu {
    VkPhysicalDevice physical;
    VkDevice device;
    VkQueue queue;
    uint32_t family;
};

Gpu openGpu(Cleanup& cleanup) {
    VkApplicationInfo app{.sType = VK_STRUCTURE_TYPE_APPLICATION_INFO, .apiVersion = VK_API_VERSION_1_1};
    VkInstanceCreateInfo instanceInfo{.sType = VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO, .pApplicationInfo = &app};
    VkInstance instance;
    check(vkCreateInstance(&instanceInfo, nullptr, &instance), "vkCreateInstance");
    cleanup.add([=] { vkDestroyInstance(instance, nullptr); });

    Gpu gpu{};
    uint32_t count = 1;
    const VkResult listed = vkEnumeratePhysicalDevices(instance, &count, &gpu.physical);
    check(listed == VK_INCOMPLETE ? VK_SUCCESS : listed, "vkEnumeratePhysicalDevices");
    require(count > 0, "No Vulkan device");
    VkPhysicalDeviceProperties properties;
    vkGetPhysicalDeviceProperties(gpu.physical, &properties);
    require(properties.apiVersion >= VK_API_VERSION_1_1, "The GPU has no Vulkan 1.1");

    const char* extensions[] = {
        VK_ANDROID_EXTERNAL_MEMORY_ANDROID_HARDWARE_BUFFER_EXTENSION_NAME,
        VK_EXT_QUEUE_FAMILY_FOREIGN_EXTENSION_NAME,
    };
    vkEnumerateDeviceExtensionProperties(gpu.physical, nullptr, &count, nullptr);
    std::vector<VkExtensionProperties> available(count);
    vkEnumerateDeviceExtensionProperties(gpu.physical, nullptr, &count, available.data());
    for (const char* name : extensions) {
        bool found = false;
        for (const auto& extension : available) found |= strcmp(extension.extensionName, name) == 0;
        if (!found) throw Failure{true, std::string("No ") + name};
    }

    VkPhysicalDeviceSamplerYcbcrConversionFeatures conversion{
        .sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SAMPLER_YCBCR_CONVERSION_FEATURES};
    VkPhysicalDeviceFeatures2 features{.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2, .pNext = &conversion};
    vkGetPhysicalDeviceFeatures2(gpu.physical, &features);
    require(conversion.samplerYcbcrConversion, "No samplerYcbcrConversion");

    vkGetPhysicalDeviceQueueFamilyProperties(gpu.physical, &count, nullptr);
    std::vector<VkQueueFamilyProperties> families(count);
    vkGetPhysicalDeviceQueueFamilyProperties(gpu.physical, &count, families.data());
    while (gpu.family < count && !(families[gpu.family].queueFlags & VK_QUEUE_COMPUTE_BIT)) ++gpu.family;
    require(gpu.family < count, "No compute queue");

    const float priority = 1;
    VkDeviceQueueCreateInfo queueInfo{.sType = VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO,
                                      .queueFamilyIndex = gpu.family,
                                      .queueCount = 1,
                                      .pQueuePriorities = &priority};
    VkDeviceCreateInfo deviceInfo{.sType = VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO,
                                  .pNext = &conversion,
                                  .queueCreateInfoCount = 1,
                                  .pQueueCreateInfos = &queueInfo,
                                  .enabledExtensionCount = 2,
                                  .ppEnabledExtensionNames = extensions};
    check(vkCreateDevice(gpu.physical, &deviceInfo, nullptr, &gpu.device), "vkCreateDevice");
    cleanup.add([=] { vkDestroyDevice(gpu.device, nullptr); });
    vkGetDeviceQueue(gpu.device, gpu.family, 0, &gpu.queue);
    return gpu;
}

struct Frame {
    VkImage image;
    VkImageView view;
    VkSampler sampler;
    bool wholeNumbers;
};

/**
 * Makes the memory of [buffer] a Vulkan image. Nothing is copied.
 * - YUV always goes through a YCbCr conversion. RAW does so only if the driver has no Vulkan format for it.
 * - The conversion is set to RGB identity, so that the shader gets the stored values.
 */
Frame importFrame(const Gpu& gpu, AHardwareBuffer* buffer, bool isYuv, std::string& info, Cleanup& cleanup) {
    AHardwareBuffer_Desc desc;
    AHardwareBuffer_describe(buffer, &desc);
    const auto getProperties = reinterpret_cast<PFN_vkGetAndroidHardwareBufferPropertiesANDROID>(
        vkGetDeviceProcAddr(gpu.device, "vkGetAndroidHardwareBufferPropertiesANDROID"));
    VkAndroidHardwareBufferFormatPropertiesANDROID format{
        .sType = VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_PROPERTIES_ANDROID};
    VkAndroidHardwareBufferPropertiesANDROID properties{
        .sType = VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_PROPERTIES_ANDROID, .pNext = &format};
    require(getProperties != nullptr, "No vkGetAndroidHardwareBufferPropertiesANDROID");
    check(getProperties(gpu.device, buffer, &properties), "vkGetAndroidHardwareBufferPropertiesANDROID");
    char text[160];
    snprintf(text, sizeof(text), "buffer format 0x%x, VkFormat %d, external format 0x%llx, features 0x%x", desc.format,
             format.format, static_cast<unsigned long long>(format.externalFormat), format.formatFeatures);
    info = text;
    const bool isExternal = format.format == VK_FORMAT_UNDEFINED;
    require(!isExternal || format.externalFormat != 0, "The driver has no format for this buffer");
    require(format.formatFeatures & VK_FORMAT_FEATURE_SAMPLED_IMAGE_BIT, "The driver cannot sample this format");

    const auto start = std::chrono::steady_clock::now();
    Frame frame{};
    frame.wholeNumbers = format.format == VK_FORMAT_R8_UINT || format.format == VK_FORMAT_R16_UINT || format.format == VK_FORMAT_R32_UINT;
    VkExternalFormatANDROID externalFormat{.sType = VK_STRUCTURE_TYPE_EXTERNAL_FORMAT_ANDROID,
                                           .externalFormat = isExternal ? format.externalFormat : 0};
    VkExternalMemoryImageCreateInfo externalMemory{
        .sType = VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO,
        .pNext = &externalFormat,
        .handleTypes = VK_EXTERNAL_MEMORY_HANDLE_TYPE_ANDROID_HARDWARE_BUFFER_BIT_ANDROID};
    VkImageCreateInfo imageInfo{.sType = VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO,
                                .pNext = &externalMemory,
                                .imageType = VK_IMAGE_TYPE_2D,
                                .format = format.format,
                                .extent = {desc.width, desc.height, 1},
                                .mipLevels = 1,
                                .arrayLayers = 1,
                                .samples = VK_SAMPLE_COUNT_1_BIT,
                                .tiling = VK_IMAGE_TILING_OPTIMAL,
                                .usage = VK_IMAGE_USAGE_SAMPLED_BIT};
    check(vkCreateImage(gpu.device, &imageInfo, nullptr, &frame.image), "vkCreateImage");
    cleanup.add([=] { vkDestroyImage(gpu.device, frame.image, nullptr); });

    VkMemoryDedicatedAllocateInfo dedicated{.sType = VK_STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO, .image = frame.image};
    VkImportAndroidHardwareBufferInfoANDROID import{
        .sType = VK_STRUCTURE_TYPE_IMPORT_ANDROID_HARDWARE_BUFFER_INFO_ANDROID, .pNext = &dedicated, .buffer = buffer};
    require(properties.memoryTypeBits != 0, "The driver has no memory type for this buffer");
    VkMemoryAllocateInfo memoryInfo{.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
                                    .pNext = &import,
                                    .allocationSize = properties.allocationSize,
                                    .memoryTypeIndex = static_cast<uint32_t>(__builtin_ctz(properties.memoryTypeBits))};
    VkDeviceMemory memory;
    check(vkAllocateMemory(gpu.device, &memoryInfo, nullptr, &memory), "Importing the buffer with vkAllocateMemory");
    cleanup.add([=] { vkFreeMemory(gpu.device, memory, nullptr); });
    check(vkBindImageMemory(gpu.device, frame.image, memory, 0), "vkBindImageMemory");
    const std::chrono::duration<double, std::milli> elapsed = std::chrono::steady_clock::now() - start;
    snprintf(text, sizeof(text), ", import %.2f ms", elapsed.count());
    info += text;

    VkSamplerYcbcrConversionInfo conversion{.sType = VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_INFO};
    const void* conversionLink = nullptr;
    if (isYuv || isExternal) {
        VkSamplerYcbcrConversionCreateInfo conversionInfo{.sType = VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_CREATE_INFO,
                                                          .pNext = &externalFormat,
                                                          .format = format.format,
                                                          .ycbcrModel = VK_SAMPLER_YCBCR_MODEL_CONVERSION_RGB_IDENTITY,
                                                          .ycbcrRange = VK_SAMPLER_YCBCR_RANGE_ITU_FULL,
                                                          .components = format.samplerYcbcrConversionComponents,
                                                          .xChromaOffset = format.suggestedXChromaOffset,
                                                          .yChromaOffset = format.suggestedYChromaOffset,
                                                          .chromaFilter = VK_FILTER_NEAREST};
        check(vkCreateSamplerYcbcrConversion(gpu.device, &conversionInfo, nullptr, &conversion.conversion),
              "vkCreateSamplerYcbcrConversion");
        cleanup.add([=] { vkDestroySamplerYcbcrConversion(gpu.device, conversion.conversion, nullptr); });
        conversionLink = &conversion;
    }

    VkSamplerCreateInfo samplerInfo{.sType = VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO,
                                    .pNext = conversionLink,
                                    .magFilter = VK_FILTER_NEAREST,
                                    .minFilter = VK_FILTER_NEAREST,
                                    .addressModeU = VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE,
                                    .addressModeV = VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE,
                                    .addressModeW = VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE};
    check(vkCreateSampler(gpu.device, &samplerInfo, nullptr, &frame.sampler), "vkCreateSampler");
    cleanup.add([=] { vkDestroySampler(gpu.device, frame.sampler, nullptr); });
    VkImageViewCreateInfo viewInfo{.sType = VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO,
                                   .pNext = conversionLink,
                                   .image = frame.image,
                                   .viewType = VK_IMAGE_VIEW_TYPE_2D,
                                   .format = format.format,
                                   .subresourceRange = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1}};
    check(vkCreateImageView(gpu.device, &viewInfo, nullptr, &frame.view), "vkCreateImageView");
    cleanup.add([=] { vkDestroyImageView(gpu.device, frame.view, nullptr); });
    return frame;
}

struct Buffer {
    VkBuffer buffer;
    void* data;
};

Buffer createBuffer(const Gpu& gpu, VkDeviceSize size, Cleanup& cleanup) {
    Buffer result{};
    VkBufferCreateInfo info{.sType = VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO, .size = size, .usage = VK_BUFFER_USAGE_STORAGE_BUFFER_BIT};
    check(vkCreateBuffer(gpu.device, &info, nullptr, &result.buffer), "vkCreateBuffer");
    cleanup.add([=] { vkDestroyBuffer(gpu.device, result.buffer, nullptr); });
    VkMemoryRequirements requirements;
    vkGetBufferMemoryRequirements(gpu.device, result.buffer, &requirements);
    VkPhysicalDeviceMemoryProperties types;
    vkGetPhysicalDeviceMemoryProperties(gpu.physical, &types);
    const VkMemoryPropertyFlags wanted = VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT;
    uint32_t type = 0;
    while (type < types.memoryTypeCount &&
           (!(requirements.memoryTypeBits & (1u << type)) || (types.memoryTypes[type].propertyFlags & wanted) != wanted)) {
        ++type;
    }
    VkMemoryAllocateInfo allocation{
        .sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO, .allocationSize = requirements.size, .memoryTypeIndex = type};
    VkDeviceMemory memory;
    check(vkAllocateMemory(gpu.device, &allocation, nullptr, &memory), "vkAllocateMemory");
    cleanup.add([=] { vkFreeMemory(gpu.device, memory, nullptr); });
    check(vkBindBufferMemory(gpu.device, result.buffer, memory, 0), "vkBindBufferMemory");
    check(vkMapMemory(gpu.device, memory, 0, VK_WHOLE_SIZE, 0, &result.data), "vkMapMemory");
    return result;
}

/** Returns four values for each point. [points] are texture coordinates. */
std::vector<float> samplePoints(const Gpu& gpu, const Frame& frame, const std::vector<float>& points,
                                const std::vector<uint32_t>& shader, Cleanup& cleanup) {
    const uint32_t count = points.size() / 2;
    const Buffer input = createBuffer(gpu, points.size() * sizeof(float), cleanup);
    const Buffer output = createBuffer(gpu, count * 4 * sizeof(float), cleanup);
    memcpy(input.data, points.data(), points.size() * sizeof(float));

    const VkDescriptorSetLayoutBinding bindings[] = {
        {0, VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, 1, VK_SHADER_STAGE_COMPUTE_BIT, &frame.sampler},
        {1, VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, 1, VK_SHADER_STAGE_COMPUTE_BIT, nullptr},
        {2, VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, 1, VK_SHADER_STAGE_COMPUTE_BIT, nullptr},
    };
    VkDescriptorSetLayoutCreateInfo setLayoutInfo{
        .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO, .bindingCount = 3, .pBindings = bindings};
    VkDescriptorSetLayout setLayout;
    check(vkCreateDescriptorSetLayout(gpu.device, &setLayoutInfo, nullptr, &setLayout), "vkCreateDescriptorSetLayout");
    cleanup.add([=] { vkDestroyDescriptorSetLayout(gpu.device, setLayout, nullptr); });
    VkPipelineLayoutCreateInfo layoutInfo{
        .sType = VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO, .setLayoutCount = 1, .pSetLayouts = &setLayout};
    VkPipelineLayout layout;
    check(vkCreatePipelineLayout(gpu.device, &layoutInfo, nullptr, &layout), "vkCreatePipelineLayout");
    cleanup.add([=] { vkDestroyPipelineLayout(gpu.device, layout, nullptr); });
    VkShaderModuleCreateInfo moduleInfo{
        .sType = VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO, .codeSize = shader.size() * 4, .pCode = shader.data()};
    VkShaderModule module;
    check(vkCreateShaderModule(gpu.device, &moduleInfo, nullptr, &module), "vkCreateShaderModule");
    cleanup.add([=] { vkDestroyShaderModule(gpu.device, module, nullptr); });
    VkComputePipelineCreateInfo pipelineInfo{.sType = VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO,
                                             .stage = {.sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO,
                                                       .stage = VK_SHADER_STAGE_COMPUTE_BIT,
                                                       .module = module,
                                                       .pName = "main"},
                                             .layout = layout};
    VkPipeline pipeline;
    check(vkCreateComputePipelines(gpu.device, VK_NULL_HANDLE, 1, &pipelineInfo, nullptr, &pipeline), "vkCreateComputePipelines");
    cleanup.add([=] { vkDestroyPipeline(gpu.device, pipeline, nullptr); });

    // A sampler with a YCbCr conversion can take one descriptor for each plane.
    const VkDescriptorPoolSize poolSizes[] = {{VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, 4}, {VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, 2}};
    VkDescriptorPoolCreateInfo poolInfo{
        .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO, .maxSets = 1, .poolSizeCount = 2, .pPoolSizes = poolSizes};
    VkDescriptorPool pool;
    check(vkCreateDescriptorPool(gpu.device, &poolInfo, nullptr, &pool), "vkCreateDescriptorPool");
    cleanup.add([=] { vkDestroyDescriptorPool(gpu.device, pool, nullptr); });
    VkDescriptorSetAllocateInfo setInfo{
        .sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO, .descriptorPool = pool, .descriptorSetCount = 1, .pSetLayouts = &setLayout};
    VkDescriptorSet set;
    check(vkAllocateDescriptorSets(gpu.device, &setInfo, &set), "vkAllocateDescriptorSets");
    const VkDescriptorImageInfo image{frame.sampler, frame.view, VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL};
    const VkDescriptorBufferInfo buffers[] = {{input.buffer, 0, VK_WHOLE_SIZE}, {output.buffer, 0, VK_WHOLE_SIZE}};
    VkWriteDescriptorSet writes[] = {
        {.sType = VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET, .dstSet = set, .dstBinding = 0, .descriptorCount = 1,
         .descriptorType = VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER, .pImageInfo = &image},
        {.sType = VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET, .dstSet = set, .dstBinding = 1, .descriptorCount = 2,
         .descriptorType = VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, .pBufferInfo = buffers},
    };
    vkUpdateDescriptorSets(gpu.device, 2, writes, 0, nullptr);

    VkCommandPoolCreateInfo commandPoolInfo{.sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO, .queueFamilyIndex = gpu.family};
    VkCommandPool commandPool;
    check(vkCreateCommandPool(gpu.device, &commandPoolInfo, nullptr, &commandPool), "vkCreateCommandPool");
    cleanup.add([=] { vkDestroyCommandPool(gpu.device, commandPool, nullptr); });
    VkCommandBufferAllocateInfo commandInfo{.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO,
                                            .commandPool = commandPool,
                                            .level = VK_COMMAND_BUFFER_LEVEL_PRIMARY,
                                            .commandBufferCount = 1};
    VkCommandBuffer commands;
    check(vkAllocateCommandBuffers(gpu.device, &commandInfo, &commands), "vkAllocateCommandBuffers");
    VkCommandBufferBeginInfo begin{.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO,
                                   .flags = VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT};
    check(vkBeginCommandBuffer(commands, &begin), "vkBeginCommandBuffer");
    VkImageMemoryBarrier acquire{.sType = VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER,
                                 .dstAccessMask = VK_ACCESS_SHADER_READ_BIT,
                                 .oldLayout = VK_IMAGE_LAYOUT_UNDEFINED,
                                 .newLayout = VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL,
                                 .srcQueueFamilyIndex = VK_QUEUE_FAMILY_FOREIGN_EXT,
                                 .dstQueueFamilyIndex = gpu.family,
                                 .image = frame.image,
                                 .subresourceRange = {VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1}};
    vkCmdPipelineBarrier(commands, VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT, 0, 0, nullptr, 0, nullptr, 1,
                         &acquire);
    vkCmdBindPipeline(commands, VK_PIPELINE_BIND_POINT_COMPUTE, pipeline);
    vkCmdBindDescriptorSets(commands, VK_PIPELINE_BIND_POINT_COMPUTE, layout, 0, 1, &set, 0, nullptr);
    vkCmdDispatch(commands, (count + 63) / 64, 1, 1);
    VkMemoryBarrier readBack{
        .sType = VK_STRUCTURE_TYPE_MEMORY_BARRIER, .srcAccessMask = VK_ACCESS_SHADER_WRITE_BIT, .dstAccessMask = VK_ACCESS_HOST_READ_BIT};
    vkCmdPipelineBarrier(commands, VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT, VK_PIPELINE_STAGE_HOST_BIT, 0, 1, &readBack, 0, nullptr, 0,
                         nullptr);
    check(vkEndCommandBuffer(commands), "vkEndCommandBuffer");

    VkFenceCreateInfo fenceInfo{.sType = VK_STRUCTURE_TYPE_FENCE_CREATE_INFO};
    VkFence fence;
    check(vkCreateFence(gpu.device, &fenceInfo, nullptr, &fence), "vkCreateFence");
    cleanup.add([=] { vkDestroyFence(gpu.device, fence, nullptr); });
    VkSubmitInfo submit{.sType = VK_STRUCTURE_TYPE_SUBMIT_INFO, .commandBufferCount = 1, .pCommandBuffers = &commands};
    check(vkQueueSubmit(gpu.queue, 1, &submit, fence), "vkQueueSubmit");
    const VkResult finished = vkWaitForFences(gpu.device, 1, &fence, VK_TRUE, kTimeoutNs);
    if (finished == VK_TIMEOUT) cleanup.forget();  // The GPU still uses these objects, so they stay.
    check(finished, "Waiting for the GPU");
    const auto* values = static_cast<const float*>(output.data);
    return {values, values + count * 4};
}

std::vector<uint32_t> readShader(JNIEnv* env, jbyteArray bytes) {
    std::vector<uint32_t> code(env->GetArrayLength(bytes) / 4);
    env->GetByteArrayRegion(bytes, 0, code.size() * 4, reinterpret_cast<jbyte*>(code.data()));
    return code;
}

}  // namespace

extern "C" JNIEXPORT jfloatArray JNICALL Java_com_vipuljha_camphore_probe_VulkanImport_sample(
    JNIEnv* env, jobject, jobject hardwareBuffer, jboolean isYuv, jfloatArray points, jbyteArray shader, jbyteArray uintShader,
    jobjectArray info) {
    std::string text;
    std::vector<float> values;
    std::string error;
    bool refused = false;
    try {
        std::vector<float> coordinates(env->GetArrayLength(points));
        env->GetFloatArrayRegion(points, 0, coordinates.size(), coordinates.data());
        Cleanup cleanup;
        const Gpu gpu = openGpu(cleanup);
        AHardwareBuffer* buffer = AHardwareBuffer_fromHardwareBuffer(env, hardwareBuffer);
        const Frame frame = importFrame(gpu, buffer, isYuv, text, cleanup);
        values = samplePoints(gpu, frame, coordinates, readShader(env, frame.wholeNumbers ? uintShader : shader), cleanup);
    } catch (const Failure& failure) {
        error = text.empty() ? failure.message : failure.message + " (" + text + ")";
        refused = failure.refused;
    } catch (const std::exception& exception) {
        error = exception.what();
    }
    if (!error.empty()) {
        env->ThrowNew(env->FindClass(refused ? "com/vipuljha/camphore/probe/RefusedException" : "java/lang/IllegalStateException"),
                      error.c_str());
        return nullptr;
    }
    env->SetObjectArrayElement(info, 0, env->NewStringUTF(text.c_str()));
    jfloatArray result = env->NewFloatArray(values.size());
    env->SetFloatArrayRegion(result, 0, values.size(), values.data());
    return result;
}
